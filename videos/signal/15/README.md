Participants:
- Mallory
- Alice
- Bob
- Carol

Mallory sends duplicates from two different devices
to make Alice's Desktop client accept both messages.

Reactions or votes also go to the wrong message.

To make it clear which device belongs to which account, we send:
- I'm Mallory's device
- I'm Mallory's other device
- I'm Alice's device

`31337` is used for the duplicated timestamp of the two polls.

The *desktop client* will show both polls, and reactions from
Android clients referencing the first poll go to the wrong poll.
