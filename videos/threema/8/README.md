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

Just Mallory sending different poll closes
for A, B and C

(A -> normal close, B -> shuffled close, C ->
no close at first, then tries to vote, then
random close)

Cusutom client inputs:

Let 124 be the ID of the poll found in the UI

* ```
  /exclude 96EM97S7 8SCTH69E
  /closeNormalFakedTitle 124 Alternative Title
  ```

* ```
  /exclude DCA7XF5R 8SCTH69E
  /closeShuffled 124
  ```

* ```
  /exclude DCA7XF5R 96EM97S7
  /closeRandom 124
  ```
