// Copyright 2022 Signal Messenger, LLC
// SPDX-License-Identifier: AGPL-3.0-only

import { ContentHint } from '@signalapp/libsignal-client';

import { getSendOptionsForRecipients } from '../../util/getSendOptions.preload.js';
import { isGroupV2 } from '../../util/whatTypeOfConversation.dom.js';
import {
  handleMultipleSendErrors,
  maybeExpandErrors,
} from './handleMultipleSendErrors.std.js';
import { wrapWithSyncMessageSend } from '../../util/wrapWithSyncMessageSend.preload.js';
import * as Bytes from '../../Bytes.std.js';
import { strictAssert } from '../../util/assert.std.js';
import { ourProfileKeyService } from '../../services/ourProfileKey.std.js';

import type { ConversationModel } from '../../models/conversations.preload.js';
import type { GroupV2InfoType, SendOptionsType } from '../../textsecure/SendMessage.preload.js';
import type {
  GroupUpdateJobData,
  ConversationQueueJobBundle,
} from '../conversationJobQueue.preload.js';
import { getUntrustedConversationServiceIds } from './getUntrustedConversationServiceIds.dom.js';
import { sendToGroup } from '../../util/sendToGroup.preload.js';
import { getValidRecipients } from './getValidRecipients.dom.js';
import { ServiceIdString } from '../../types/ServiceId.std.js';
import { FanoutModeType } from '../../types/FanoutMode.std.js';
import { patchSenderKeyTarget } from './patchSenderKeyTarget.preload.js';

// Note: because we don't have a recipient map, if some sends fail, we will resend this
//   message to folks that got it on the first go-round. This is okay, because receivers
//   will drop this as an empty message if they already know about its revision.
export async function sendGroupUpdate(
  conversation: ConversationModel,
  {
    isFinalAttempt,
    shouldContinue,
    timeRemaining,
    timestamp,
    log,
  }: ConversationQueueJobBundle,
  data: GroupUpdateJobData
): Promise<void> {
  const logId = `sendGroupUpdate/${conversation.idForLogging()}`;

  if (!shouldContinue) {
    log.info(`${logId}: Ran out of time. Giving up on sending group update`);
    return;
  }

  if (!isGroupV2(conversation.attributes)) {
    log.error(
      `${logId}: Conversation is not GroupV2, cannot send group update!`
    );
    return;
  }

  log.info(`${logId}: starting with timestamp ${timestamp}`);

  const { groupChangeBase64, recipients: jobRecipients, revision } = data;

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

  const originalRecipients = getValidRecipients(jobRecipients, { log, logId });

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
      `Group update blocked because ${untrustedServiceIds.length} conversation(s) were untrusted. Failing this attempt.`
    );
  }

  const sendOptions: SendOptionsType = { ...(await getSendOptionsForRecipients(recipients)), excludedDevices };

  const contentHint = ContentHint.Resendable;
  const sendType = 'groupChange';

  const groupChange = groupChangeBase64
    ? Bytes.fromBase64(groupChangeBase64)
    : undefined;

  let profileKey: Uint8Array | undefined;
  if (conversation.get('profileSharing')) {
    profileKey = await ourProfileKeyService.get();
  }

  const groupV2Info = conversation.getGroupV2Info();
  strictAssert(groupV2Info, 'groupV2Info missing');
  const groupV2: GroupV2InfoType = {
    ...groupV2Info,
    revision,
    members: recipients,
    groupChange,
  };

  let fanoutMode: FanoutModeType = 'server';
  try {
    const state = window.reduxStore.getState();
    const getFanout = (await import('../../state/selectors/composer.preload.js'))
      .getFanoutModeSelector;
    fanoutMode = getFanout(state)(conversation.id);
  } catch {}

  try {
    await conversation.queueJob(
      'conversationQueue/sendGroupUpdate',
      async abortSignal =>
        wrapWithSyncMessageSend({
          conversation,
          logId,
          messageIds: [],
          send: async () =>
            sendToGroup({
              abortSignal,
              isOverride: recipients.length < 2 && recipients.length !== originalRecipients.length,
              groupSendOptions: {
                groupV2,
                timestamp,
                profileKey,
              },
              contentHint,
              messageId: undefined,
              sendOptions,
              sendTarget: patchSenderKeyTarget(conversation.toSenderKeyTarget(), fanoutMode),
              sendType,
              urgent: false,
            }),
          sendType,
          timestamp,
        })
    );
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
