/*  _____ _
 * |_   _| |_  _ _ ___ ___ _ __  __ _
 *   | | | ' \| '_/ -_) -_) '  \/ _` |_
 *   |_| |_||_|_| \___\___|_|_|_\__,_(_)
 *
 * Threema for Android
 * Copyright (c) 2023-2025 Threema GmbH
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License, version 3,
 * as published by the Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */

package ch.threema.app.tasks

import ch.threema.app.managers.ServiceManager
import ch.threema.app.messagereceiver.MessageReceiver.MessageReceiverType
import ch.threema.app.messagereceiver.MessageReceiver.Type_CONTACT
import ch.threema.app.messagereceiver.MessageReceiver.Type_GROUP
import ch.threema.domain.protocol.csp.messages.GroupTextMessage
import ch.threema.domain.protocol.csp.messages.TextMessage
import ch.threema.domain.taskmanager.ActiveTaskCodec
import ch.threema.domain.taskmanager.CommandMatcher
import ch.threema.domain.taskmanager.Task
import ch.threema.domain.taskmanager.TaskCodec
import ch.threema.domain.types.Identity
import kotlinx.serialization.Serializable

class OutgoingTextMessageTask(
    private val messageModelId: Int,
    @MessageReceiverType
    private val receiverType: Int,
    private var recipientIdentities: Set<Identity>,
    serviceManager: ServiceManager,
) : OutgoingCspMessageTask(serviceManager) {
    override val type: String = "OutgoingTextMessageTask"

    override suspend fun runSendingSteps(handle: ActiveTaskCodec) {
        when (receiverType) {
            Type_CONTACT -> sendContactMessage(handle)
            Type_GROUP -> sendGroupMessage(handle)
            else -> throw IllegalStateException("Invalid message receiver type $receiverType")
        }
    }

    override fun onSendingStepsFailed(e: Exception) {
        getMessageModel(receiverType, messageModelId)?.saveWithStateFailed()
    }

    private suspend fun sendContactMessage(handle: ActiveTaskCodec) {
        val messageModel = getContactMessageModel(messageModelId) ?: return

        // Create the message
        val message = TextMessage()
        message.text = messageModel.bodyAndQuotedMessageId

        sendContactMessage(
            message,
            messageModel,
            messageModel.identity!!,
            ensureMessageId(messageModel),
            messageModel.createdAt!!,
            handle,
        )
    }

    private suspend fun sendGroupMessage(handle: ActiveTaskCodec) {
        val messageModel = getGroupMessageModel(messageModelId) ?: return

        val group = groupService.getById(messageModel.groupId)
            ?: throw IllegalStateException("Could not get group for message model ${messageModel.apiMessageId}")

        val textIncludingQuote = messageModel.bodyAndQuotedMessageId

        suspend fun sendIt(recipients: Set<Identity>, textToSend: String, overrides: Map<Identity, String>) {
            for ((overrideRecipient, overrideText) in overrides) {
                if (!recipientIdentities.contains(overrideRecipient)) {
                    continue
                }
                sendGroupMessage(
                    group,
                    setOf(overrideRecipient),
                    messageModel,
                    messageModel.createdAt!!,
                    ensureMessageId(messageModel),
                    {
                        GroupTextMessage().apply {
                            text = overrideText
                        }
                    },
                    handle,
                )
            }

            sendGroupMessage(
                group,
                recipients.filter { recipient -> !overrides.keys.contains(recipient) }.toSet(),
                messageModel,
                messageModel.createdAt!!,
                ensureMessageId(messageModel),
                {
                    GroupTextMessage().apply {
                        text = textToSend
                    }
                },
                handle,
            )
        }

        val linesToSend: MutableList<String> = mutableListOf()
        val overrides: MutableMap<Identity, String> = mutableMapOf()
        val commandMatcher = CommandMatcher()
        for (line in textIncludingQuote?.lines()?: mutableListOf()) {
            val (command, arguments) = commandMatcher.matchCommand(line)
            when (command.lowercase()) {
                "override" -> {
                    val numArguments = 2
                    val splitArguments = arguments.split("\\s+".toRegex(), numArguments)
                    if (splitArguments.size == numArguments) {
                        val (overrideRecipient, overrideText) = splitArguments
                        overrides[overrideRecipient] = overrideText
                    }
                }
                "overrideMod".lowercase() -> {
                    val overrideText = arguments
                    overrides[group.creatorIdentity] = overrideText
                }
                "excludeMod".lowercase() -> {
                    recipientIdentities = recipientIdentities.filter { recipient -> recipient != group.creatorIdentity }.toSet()
                }
                "exclude" -> {
                    val excludedRecipients = arguments.split("\\s+".toRegex())
                    recipientIdentities = recipientIdentities.filter { recipient -> !excludedRecipients.contains(recipient) }.toSet()
                }
                else -> {
                    linesToSend.add(line)
                }
            }
        }

        sendIt(recipientIdentities, linesToSend.joinToString("\n"), overrides)
    }

    override fun serialize(): SerializableTaskData =
        OutgoingTextMessageData(
            messageModelId,
            receiverType,
            recipientIdentities,
        )

    @Serializable
    class OutgoingTextMessageData(
        private val messageModelId: Int,
        @MessageReceiverType
        private val receiverType: Int,
        private val recipientIdentities: Set<Identity>,
    ) : SerializableTaskData {
        override fun createTask(serviceManager: ServiceManager): Task<*, TaskCodec> =
            OutgoingTextMessageTask(
                messageModelId,
                receiverType,
                recipientIdentities,
                serviceManager,
            )
    }
}
