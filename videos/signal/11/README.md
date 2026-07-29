Participants:
- Mallory
- Alice
- Bob
- Carol

Sending a different poll to some device of an account
(Alice) with the same timestamp
(which means votes by others will be interpreted!)
(first only to the desktop, then only to everyone else).

This could be used to mess up a user's vote
if one knows the device they will be voting on.
In any case, the state will be different across their
devices.

To make it clear which device belongs to whom, we send these:
- I'm Alice's primary device
- I'm Alice's other device

Then polls are created (second poll to everyone will have the same timestamp
as the first one).
