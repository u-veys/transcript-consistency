# PoC Videos for WhatsApp Group Messaging

These videos document proof-of-concept (PoC) scenarios demonstrating weaknesses in WhatsApp group messaging semantics. The scenarios show how inconsistent or selective message delivery can occur within a single group conversation.

Messages are sent using a command-line client acting as the sender. The recorded iPhone and Android devices represent different group participants.

---

## Video Descriptions

### Message Equivocation in Group Conversations

File: DemoMessageEquivocation.mp4

Demonstrates that different message contents can be delivered to different members of the same WhatsApp group conversation. Although the messages appear to originate from a single group message, recipients receive conflicting information.

This scenario highlights the absence of enforced message consistency across group participants.

---

### Selective Message Delivery to Group Members

File: DemoRecipientExclusion.mp4

Shows that a message addressed to a group can be delivered only to a subset of participants, while still appearing to be a group-wide message. Excluded participants are unaware that the message was selectively withheld.

This demonstrates that group membership alone does not guarantee message delivery to all participants.
