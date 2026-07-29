import { PollCreateType } from "./Polls.dom"

export type OverrideMessageType = {
  type: 'normal',
  text: string
} | {
  type: 'poll',
  poll: PollCreateType
}

export type OverrideType = 'normal' | 'poll';
