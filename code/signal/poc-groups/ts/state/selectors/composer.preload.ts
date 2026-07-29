// Copyright 2023 Signal Messenger, LLC
// SPDX-License-Identifier: AGPL-3.0-only

import { createSelector } from 'reselect';

import type { StateType } from '../reducer.preload.js';
import type {
  ComposerStateType,
  QuotedMessageForComposerType,
} from '../ducks/composer.preload.js';
import { getComposerStateForConversation } from '../ducks/composer.preload.js';
import type { ServiceIdString } from '../../types/ServiceId.std.js';
import { FanoutModeType } from '../../types/FanoutMode.std.js';
import { OverrideMessageType } from '../../types/OverrideMessageType.std.js';

export const getComposerState = (state: StateType): ComposerStateType =>
  state.composer;

export const getComposerStateForConversationIdSelector = createSelector(
  getComposerState,
  composer => (conversationId: string) =>
    getComposerStateForConversation(composer, conversationId)
);

export const getQuotedMessageSelector = createSelector(
  getComposerStateForConversationIdSelector,
  composerStateForConversationIdSelector =>
    (conversationId: string): QuotedMessageForComposerType | undefined =>
      composerStateForConversationIdSelector(conversationId).quotedMessage
);

export const getExcludedServiceIdsSelector = createSelector(
  getComposerStateForConversationIdSelector,
  composerStateForConversationIdSelector =>
    (conversationId: string): ReadonlyArray<ServiceIdString> =>
      composerStateForConversationIdSelector(conversationId)
        .excludedServiceIds || []
);

export const getExcludedDevicesSelector = createSelector(
  getComposerStateForConversationIdSelector,
  composerStateForConversationIdSelector =>
    (conversationId: string): Record<ServiceIdString, ReadonlyArray<number>> =>
      composerStateForConversationIdSelector(conversationId)
        .excludedDevices || {}
);

export const getTimestampOverrideSelector = createSelector(
  getComposerStateForConversationIdSelector,
  composerStateForConversationIdSelector =>
    (conversationId: string): number =>
      composerStateForConversationIdSelector(conversationId)
        .timestampOverride || 0
);

export const getQuotedTextOverrideSelector = createSelector(
  getComposerStateForConversationIdSelector,
  composerStateForConversationIdSelector =>
    (conversationId: string): string =>
      composerStateForConversationIdSelector(conversationId)
        .quotedTextOverride || ""
);

export const getOverridesByServiceIdSelector = createSelector(
  getComposerStateForConversationIdSelector,
  composerStateForConversationIdSelector =>
    (conversationId: string): Record<ServiceIdString, OverrideMessageType> =>
      composerStateForConversationIdSelector(conversationId)
        .overridesByServiceId || {}
);

export const getFanoutModeSelector = createSelector(
  getComposerStateForConversationIdSelector,
  composerStateForConversationIdSelector =>
    (conversationId: string): FanoutModeType =>
      composerStateForConversationIdSelector(conversationId).fanoutMode || 'server'
);
