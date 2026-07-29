Threema IDs:
- RJMEXKTK (Mallory)
- DCA7XF5R (Alice)
- 96EM97S7 (Bob)
- 8SCTH69E (Carol)

These Threema IDs are from anonymous accounts only used
for testing purposes -- all accounts block messages from any
other Threema user

Participants:
- Mallory (malicious)
- Alice
- Bob
- Carol

Just Mallory sending hidden votes to
the poll creator (Alice), which happens in the custom client
when an option is pressed twice (the option is enabled,
but value `2` is only sent to the creator and other
participants do not receive the vote).
Since the creator broadcasts the result at the end, we
see the modified result when the poll is closed.
