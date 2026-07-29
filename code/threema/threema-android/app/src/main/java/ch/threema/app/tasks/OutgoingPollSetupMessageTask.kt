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
import ch.threema.app.messagereceiver.MessageReceiver
import ch.threema.app.messagereceiver.MessageReceiver.MessageReceiverType
import ch.threema.domain.protocol.csp.messages.ballot.BallotData
import ch.threema.domain.protocol.csp.messages.ballot.BallotId
import ch.threema.domain.protocol.csp.messages.ballot.GroupPollSetupMessage
import ch.threema.domain.protocol.csp.messages.ballot.PollSetupMessage
import ch.threema.domain.taskmanager.ActiveTaskCodec
import ch.threema.domain.taskmanager.CommandMatcher
import ch.threema.domain.taskmanager.CustomCloseType
import ch.threema.domain.taskmanager.ECustomCloseType
import ch.threema.domain.taskmanager.Task
import ch.threema.domain.taskmanager.TaskCodec
import ch.threema.domain.types.Identity
import kotlinx.serialization.Serializable
import kotlin.random.Random

class OutgoingPollSetupMessageTask(
    private val messageModelId: Int,
    @MessageReceiverType
    private val receiverType: Int,
    private val recipientIdentities: Set<Identity>,
    private val ballotId: BallotId,
    private var ballotData: BallotData,
    private val serviceManager: ServiceManager,
    private val closeType: CustomCloseType?
) : OutgoingCspMessageTask(serviceManager) {
    override val type: String = "OutgoingPollSetupMessageTask"

    override suspend fun runSendingSteps(handle: ActiveTaskCodec) {
        when (receiverType) {
            MessageReceiver.Type_CONTACT -> sendContactMessage(handle)
            MessageReceiver.Type_GROUP -> sendGroupMessage(handle)
            else -> throw IllegalStateException("Invalid message receiver type $receiverType")
        }
    }

    override fun onSendingStepsFailed(e: Exception) {
        getMessageModel(receiverType, messageModelId)?.saveWithStateFailed()
    }

    private fun getShuffledIndices(): List<Int> {
        return ballotData.choiceList.indices.shuffled()
    }

    private fun shuffleBallotOptions(ballotData: BallotData, shuffledIndices: List<Int>): BallotData {
        val overrideMap = mutableMapOf<Int, String>()
        for (choiceIdx in ballotData.choiceList.indices) {
            overrideMap[choiceIdx] = ballotData.choiceList[shuffledIndices[choiceIdx]].name
        }
        return ballotData.override(overrideMap)
    }

    private fun randomizeBallotResults(members: List<String>) {
        // Make all participants participate
        ballotData.participants = members.shuffled()

        val random = Random.Default

        val choiceListIndices = ballotData.choiceList.map { it.id }
        val choiceMap = mutableMapOf<Int, MutableList<String>>()
        for (choice in choiceListIndices) {
            choiceMap.putIfAbsent(choice, mutableListOf())
        }
        for (participant in ballotData.participants) {
            val randomChoice = random.nextInt(choiceListIndices.max() + 1)
            choiceMap[randomChoice]?.add(participant)
        }

        fun getResults(choiceIndex: Int): IntArray {
            // Note that other positive values would also impact the result, we only use 1, though
            return ballotData.participants.map { if (choiceMap[choiceIndex]?.contains(it)?: false) 1 else 0 }.toIntArray()
        }

        ballotData.choiceList.forEach { it.setResults(getResults(it.id)) }
    }

    private fun fixBallotData(members: List<String>): List<Int>? {
        var res: List<Int>? = null
        when (ballotData.state) {
            BallotData.State.CLOSED -> {
                when (closeType?.closeType) {
                    ECustomCloseType.NORMAL -> {}
                    ECustomCloseType.SHUFFLED -> {
                        res = getShuffledIndices()
                    }
                    ECustomCloseType.RANDOM -> {
                        randomizeBallotResults(members)
                    }
                    null -> {}
                }
                }
            BallotData.State.OPEN -> {
            }
        }
        return res
    }

    private suspend fun sendContactMessage(handle: ActiveTaskCodec) {
        val messageModel = getContactMessageModel(messageModelId) ?: return

        fixBallotData(listOf(messageModel.identity!!, serviceManager.identityStore.getIdentity()!!))

        // Create the message
        val message = PollSetupMessage().also {
            it.ballotCreatorIdentity = serviceManager.identityStore.getIdentity()
            it.ballotId = ballotId
            it.ballotData = ballotData
        }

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

        val group = serviceManager.groupService.getById(messageModel.groupId)
            ?: throw IllegalStateException("Could not get group for message model ${messageModel.apiMessageId}")

        val shuffledIndices = fixBallotData(serviceManager.groupService.getMembers(group).map { it.identity })

        suspend fun sendIt(ballotData: BallotData, recipients: Set<Identity>) {
            sendGroupMessage(
                group,
                recipients,
                messageModel,
                messageModel.createdAt!!,
                ensureMessageId(messageModel),
                {
                    GroupPollSetupMessage().also {
                        it.ballotCreatorIdentity = serviceManager.identityStore.getIdentity()
                        it.ballotId = ballotId
                        it.ballotData = ballotData
                    }
                },
                handle,
            )
        }

        val commandMatcher = CommandMatcher()

        fun handleTitleCommands(excludedRecipients: MutableList<String>, titleOverrides: MutableMap<String, String>): String {
            val regularLines: MutableList<String> = mutableListOf()
            for (line in ballotData.description.lines()) {
                val (command, arguments) = commandMatcher.matchCommand(line)
                when (command.lowercase()) {
                    "override" -> {
                        val numArguments = 2
                        val splitArguments = arguments.split("\\s+".toRegex(), numArguments)
                        if (splitArguments.size == numArguments) {
                            val (overrideRecipient, overrideText) = splitArguments
                            titleOverrides[overrideRecipient] = overrideText
                        }
                    }
                    "overrideMod".lowercase() -> {
                        titleOverrides[group.creatorIdentity] = arguments
                    }
                    "excludeMod".lowercase() -> {
                        excludedRecipients.addAll(listOf(group.creatorIdentity))
                    }
                    "exclude" -> {
                        excludedRecipients.addAll(arguments.split("\\s+".toRegex()))
                    }
                    else -> {
                        regularLines.add(line)
                    }
                }
            }
            return regularLines.joinToString("\n")
        }

        fun handleOptionCommands(optionNameOverrides: MutableMap<String, MutableMap<Int, String>>): Map<Int, String> {
            val cleanOverrides = mutableMapOf<Int, String>()
            for ((choiceId, choiceName) in ballotData.choiceList.map { Pair(it.id, it.name) }) {
                val regularLines: MutableList<String> = mutableListOf()
                for (line in choiceName.lines()) {
                    val (command, arguments) = commandMatcher.matchCommand(line)
                    when (command.lowercase()) {
                        "override" -> {
                            val numArguments = 2
                            val splitArguments = arguments.split("\\s+".toRegex(), numArguments)
                            if (splitArguments.size == numArguments) {
                                val (overrideRecipient, overrideText) = splitArguments
                                optionNameOverrides.putIfAbsent(overrideRecipient, mutableMapOf())
                                val map = optionNameOverrides[overrideRecipient]
                                map?.set(choiceId, overrideText)
                            }
                        }
                        "overrideMod".lowercase() -> {
                            val overrideRecipient = group.creatorIdentity
                            optionNameOverrides.putIfAbsent(overrideRecipient, mutableMapOf())
                            val map = optionNameOverrides[overrideRecipient]
                            map?.set(choiceId, arguments)
                        }
                        else -> {
                            regularLines.add(line)
                        }
                    }
                }
                cleanOverrides[choiceId] = regularLines.joinToString("\n")
            }
            return cleanOverrides
        }

        var fakeTitle: String? = null
        if (ballotData.state == BallotData.State.CLOSED && closeType != null && closeType.fakeTitle != null) {
            fakeTitle = closeType.fakeTitle
        }

        val excludedRecipients = mutableListOf<String>()
        val titleOverrides = mutableMapOf<String, String>()
        val cleanTitleOverride = handleTitleCommands(excludedRecipients, titleOverrides)
        val optionNameOverrides = mutableMapOf<String, MutableMap<Int, String>>()
        val cleanOptionOverrides = handleOptionCommands(optionNameOverrides)
        val cleanedBallotData = ballotData.override(fakeTitle?: cleanTitleOverride, cleanOptionOverrides)
        for (overrideRecipient in titleOverrides.keys + optionNameOverrides.keys) {
            if (excludedRecipients.contains(overrideRecipient)) {
                continue
            }

            // Prepare the modified ballot data
            var overrideBallotData = cleanedBallotData.override(
                fakeTitle?: titleOverrides[overrideRecipient],
                optionNameOverrides[overrideRecipient])
            if (shuffledIndices != null) {
                overrideBallotData = shuffleBallotOptions(overrideBallotData, shuffledIndices)
            }

            // Send it only to that recipient
            sendIt(overrideBallotData, setOf(overrideRecipient))

            // Exclude this processed recipient so we don't send another message later
            excludedRecipients.add(overrideRecipient)
        }
        // Send the unmodified data to all remaining recipients
        val remainingRecipients = recipientIdentities.filter { !excludedRecipients.contains(it) }.toSet()
        if (!remainingRecipients.isEmpty()) {
            var regularBallotData = cleanedBallotData
            if (shuffledIndices != null) {
                regularBallotData = shuffleBallotOptions(regularBallotData, shuffledIndices)
            }
            sendIt(regularBallotData, remainingRecipients)
        }
    }

    override fun serialize(): SerializableTaskData = OutgoingPollSetupMessageData(
        messageModelId,
        receiverType,
        recipientIdentities,
        ballotId.ballotId,
        ballotData.generateString(),
    )

    @Serializable
    class OutgoingPollSetupMessageData(
        private val messageModelId: Int,
        @MessageReceiverType
        private val receiverType: Int,
        private val recipientIdentities: Set<Identity>,
        private val ballotId: ByteArray,
        private val ballotData: String,
    ) : SerializableTaskData {
        override fun createTask(serviceManager: ServiceManager): Task<*, TaskCodec> =
            OutgoingPollSetupMessageTask(
                messageModelId,
                receiverType,
                recipientIdentities,
                BallotId(ballotId),
                BallotData.parse(ballotData),
                serviceManager,
                null,
            )
    }
}
