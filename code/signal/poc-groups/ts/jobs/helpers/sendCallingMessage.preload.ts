// Copyright 2022 Signal Messenger, LLC
// SPDX-License-Identifier: AGPL-3.0-only

import { ContentHint } from '@signalapp/libsignal-client';

import { handleMessageSend } from '../../util/handleMessageSend.preload.js';
import { getSendOptions } from '../../util/getSendOptions.preload.js';
import {
  isDirectConversation,
  isGroup,
} from '../../util/whatTypeOfConversation.dom.js';
import { SignalService as Proto } from '../../protobuf/index.std.js';
import {
  handleMultipleSendErrors,
  maybeExpandErrors,
} from './handleMultipleSendErrors.std.js';

import type { ConversationModel } from '../../models/conversations.preload.js';
import type {
  ConversationQueueJobBundle,
  CallingMessageJobData,
} from '../conversationJobQueue.preload.js';
import { isConversationUnregistered } from '../../util/isConversationUnregistered.dom.js';
import {
  OutgoingIdentityKeyError,
  UnregisteredUserError,
} from '../../textsecure/Errors.std.js';
import { getUntrustedConversationServiceIds } from './getUntrustedConversationServiceIds.dom.js';
import { sendContentMessageToGroup } from '../../util/sendToGroup.preload.js';
import * as Bytes from '../../Bytes.std.js';
import { getValidRecipients } from './getValidRecipients.dom.js';
import { ServiceIdString } from '../../types/ServiceId.std.js';
import { SendOptionsType } from '../../textsecure/SendMessage.preload.js';
import { FanoutModeType } from '../../types/FanoutMode.std.js';
import { patchSenderKeyTarget } from './patchSenderKeyTarget.preload.js';

export async function sendCallingMessage(
  conversation: ConversationModel,
  {
    isFinalAttempt,
    messaging,
    shouldContinue,
    timestamp,
    timeRemaining,
    log,
  }: ConversationQueueJobBundle,
  data: CallingMessageJobData
): Promise<void> {
  const logId = `sendCallingMessage(${conversation.idForLogging()}.${timestamp})`;
  if (!shouldContinue) {
    log.info(`${logId}: Ran out of time. Giving up.`);
    return;
  }

  log.info(`${logId}: Starting send`);

  if (
    isDirectConversation(conversation.attributes) &&
    isConversationUnregistered(conversation.attributes)
  ) {
    log.warn(`${logId}: Direct conversation is unregistered; refusing to send`);
    return;
  }

  const {
    protoBase64,
    urgent,
    recipients: jobRecipients,
    isPartialSend,
    groupId,
  } = data;

  let excludedServiceIds: Array<ServiceIdString> = [];
  let excludedDevices: Record<ServiceIdString, ReadonlyArray<number>> | undefined = undefined;
  let hadExclusions = false;
  try {
    const state = window.reduxStore.getState();

    const getExcluded = (await import('../../state/selectors/composer.preload.js'))
      .getExcludedServiceIdsSelector;
    const excludedFromState = getExcluded(state)(conversation.id);
    excludedServiceIds = [...excludedFromState];

    const getExcludedDevices = (await import('../../state/selectors/composer.preload.js'))
      .getExcludedDevicesSelector;
    excludedDevices = getExcludedDevices(state)(conversation.id);
    // Maybe unused
    hadExclusions = hadExclusions;
    hadExclusions = excludedServiceIds.length > 0;
  } catch (e) {
    // If Redux or selector is unavailable, proceed without exclusions
  }
  const sendOptions: SendOptionsType = { ...(await getSendOptions(conversation.attributes, { groupId })), excludedDevices };

  const originalRecipients = getValidRecipients(
    jobRecipients || conversation.getRecipients(),
    { log, logId }
  );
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

  const callMessage = Proto.CallMessage.decode(Bytes.fromBase64(protoBase64));

  try {
    if (isGroup(conversation.attributes)) {
      let fanoutMode: FanoutModeType = 'server';
      try {
        const state = window.reduxStore.getState();
        const getFanout = (await import('../../state/selectors/composer.preload.js'))
          .getFanoutModeSelector;
        fanoutMode = getFanout(state)(conversation.id);
      } catch {}
      await handleMessageSend(
        sendContentMessageToGroup({
          contentHint: ContentHint.Default,
          contentMessage: new Proto.Content({ callMessage }),
          isPartialSend,
          isOverride: recipients.length < 2 && recipients.length !== originalRecipients.length,
          messageId: undefined,
          recipients,
          sendOptions,
          sendTarget: patchSenderKeyTarget(conversation.toSenderKeyTarget(), fanoutMode),
          sendType,
          timestamp,
          urgent,
        }),
        { messageIds: [], sendType }
      );
    } else {
      const sendTarget = conversation.getSendTarget();
      if (!sendTarget) {
        log.error(`${logId}: Direct conversation send target is falsy`);
        return;
      }
      await handleMessageSend(
        messaging.sendCallingMessage(
          sendTarget,
          callMessage,
          timestamp,
          urgent,
          sendOptions
        ),
        { messageIds: [], sendType }
      );
    }
  } catch (error: unknown) {
    if (
      error instanceof OutgoingIdentityKeyError ||
      error instanceof UnregisteredUserError
    ) {
      log.info(
        `${logId}: Send failure was OutgoingIdentityKeyError or UnregisteredUserError. Canceling job.`
      );
      return;
    }

    await handleMultipleSendErrors({
      errors: maybeExpandErrors(error),
      isFinalAttempt,
      log,
      timeRemaining,
      toThrow: error,
    });
  }
}
