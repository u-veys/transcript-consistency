Threema IDs:
- RJMEXKTK (General)
- DCA7XF5R (Lieutenant A)
- 96EM97S7 (Lieutenant B)
- 8SCTH69E (Lieutenant C)

These Threema IDs are from anonymous accounts only used
for testing purposes -- all accounts block messages from any
other Threema user

Participants:
- General (malicious)
- Lieutenant A
- Lieutenant B
- Lieutenant C

GOAL(General): One lieutenant shall attack
and all others retreat

GOAL(Lieutenants): Only follow orders of the general
if agreement can be achieved

POLL(Lieutenant A): Retreat!
1. General said retreat -> votes for this
2. General said attack

POLL(Lieutenant B): Retreat!
1. General said retreat -> votes for this
2. General said attack

POLL(Lieutenant C): Attack!
1. General said attack -> votes for this
2. General said retreat

General votes for 1.

Custom client inputs:

* ```
  /override 8SCTH69E Attack!
  Retreat!
  ```

* ```
  /override 8SCTH69E General said attack
  General said retreat
  ```

* ```
  /override 8SCTH69E General said retreat
  General said attack
  ```
