// Copyright 2022 Signal Messenger, LLC
// SPDX-License-Identifier: AGPL-3.0-only

import { ContentHint } from '@signalapp/libsignal-client';

import { getSendOptions } from '../../util/getSendOptions.preload.js';
import { isGroup } from '../../util/whatTypeOfConversation.dom.js';
import {
  handleMultipleSendErrors,
  maybeExpandErrors,
} from './handleMultipleSendErrors.std.js';

import type { ConversationModel } from '../../models/conversations.preload.js';
import type {
  ConversationQueueJobBundle,
  GroupCallUpdateJobData,
} from '../conversationJobQueue.preload.js';
import { getUntrustedConversationServiceIds } from './getUntrustedConversationServiceIds.dom.js';
import { sendToGroup } from '../../util/sendToGroup.preload.js';
import { wrapWithSyncMessageSend } from '../../util/wrapWithSyncMessageSend.preload.js';
import { getValidRecipients } from './getValidRecipients.dom.js';
import { ServiceIdString } from '../../types/ServiceId.std.js';
import { SendOptionsType } from '../../textsecure/SendMessage.preload.js';
import { FanoutModeType } from '../../types/FanoutMode.std.js';
import { patchSenderKeyTarget } from './patchSenderKeyTarget.preload.js';

export async function sendGroupCallUpdate(
  conversation: ConversationModel,
  {
    isFinalAttempt,
    shouldContinue,
    timestamp,
    timeRemaining,
    log,
  }: ConversationQueueJobBundle,
  data: GroupCallUpdateJobData
): Promise<void> {
  const { eraId, urgent } = data;
  const logId = `sendCallUpdate(${conversation.idForLogging()}.${eraId})`;
  if (!shouldContinue) {
    log.info(`${logId}: Ran out of time. Giving up.`);
    return;
  }

  log.info(`${logId}: Starting send`);

  if (!isGroup(conversation.attributes)) {
    log.warn(`${logId}: Conversation is not a group; refusing to send`);
    return;
  }

  let excludedServiceIds: Array<ServiceIdString> = [];
  let excludedDevices: Record<ServiceIdString, ReadonlyArray<number>> | undefined = undefined;
  try {
    const state = window.reduxStore.getState();

    const getExcluded = (await import('../../state/selectors/composer.preload.js'))
      .getExcludedServiceIdsSelector;
    const excludedFromState = getExcluded(state)(conversation.id);
    excludedServiceIds = [...excludedFromState];

    const getExcludedDevices = (await import('../../state/selectors/composer.preload.js'))
      .getExcludedDevicesSelector;
    excludedDevices = getExcludedDevices(state)(conversation.id);
  } catch (e) {
    // If Redux or selector is unavailable, proceed without exclusions
  }

  const originalRecipients = getValidRecipients(conversation.getRecipients(), {
    log,
    logId,
  });

  const recipients = excludedServiceIds?.length
    ? originalRecipients.filter(r => !new Set(excludedServiceIds).has(r))
    : originalRecipients;

  const untrustedServiceIds = getUntrustedConversationServiceIds(recipients);
  if (untrustedServiceIds.length) {
    window.reduxActions.conversations.conversationStoppedByMissingVerification({
      conversationId: conversation.id,
      untrustedServiceIds,
    });
    throw new Error(
      `${logId}: Blocked because ${untrustedServiceIds.length} conversation(s) were untrusted. Failing this attempt.`
    );
  }

  if (recipients.length === 0) {
    log.warn(`${logId}: Giving up because there are no valid recipients.`);
    return;
  }

  const sendType = 'callingMessage';
  const groupV2 = conversation.getGroupV2Info();
  const sendOptions: SendOptionsType = { ...(await getSendOptions(conversation.attributes)), excludedDevices };
  if (!groupV2) {
    log.error(`${logId}: Conversation lacks groupV2 info!`);
    return;
  }

  let fanoutMode: FanoutModeType = 'server';
  try {
    const state = window.reduxStore.getState();
    const getFanout = (await import('../../state/selectors/composer.preload.js'))
      .getFanoutModeSelector;
    fanoutMode = getFanout(state)(conversation.id);
  } catch {}

  try {
    await wrapWithSyncMessageSend({
      conversation,
      logId,
      messageIds: [],
      send: () =>
        conversation.queueJob(logId, () =>
          sendToGroup({
            contentHint: ContentHint.Default,
            isOverride: recipients.length < 2 && recipients.length !== originalRecipients.length,
            groupSendOptions: {
              groupCallUpdate: { eraId },
              groupV2: { ...groupV2, members: recipients },
              timestamp,
            },
            messageId: undefined,
            sendOptions,
            sendTarget: patchSenderKeyTarget(conversation.toSenderKeyTarget(), fanoutMode),
            sendType,
            urgent,
          })
        ),
      sendType,
      timestamp,
    });
  } catch (error: unknown) {
    await handleMultipleSendErrors({
      errors: maybeExpandErrors(error),
      isFinalAttempt,
      log,
      timeRemaining,
      toThrow: error,
    });
  }
}
