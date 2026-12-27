--------------------------- MODULE SaveRecovery ---------------------------
\* Three complete byte identities, a torn write, and no file.
Versions == {"a", "b", "c"}
None == "absent"
VARIABLES replace, pc, j, n, o, last
disk == <<j, n, o>>
Init == /\ replace \in BOOLEAN
        /\ pc = "ready"
        /\ j \in Versions \cup {None}
        /\ n = None /\ o = None /\ last = j

\* No disk mutation at stat, read, close or failed rename. A crash at
\* any point (even mid-recovery) discards all control state.
Crash == /\ pc' = "probe" /\ UNCHANGED <<disk, last>>
Probe == /\ pc = "probe"
         /\ pc' = IF j = None /\ o # None THEN "restore" ELSE "ready"
         /\ UNCHANGED <<disk, last>>
Restore == /\ pc = "restore" /\ pc' = "probe"
           /\ j' = o /\ n' = n /\ o' = None /\ UNCHANGED last
Start == /\ pc = "ready" /\ pc' = "writing"
         /\ j' = j /\ n' = "partial" /\ o' = o /\ UNCHANGED last
Finish == /\ pc = "writing" /\ pc' = "install"
          /\ n' \in Versions \ {last} /\ UNCHANGED <<j, o, last>>
Collision == /\ pc = "install" /\ ~replace /\ j # None
             /\ pc' = "backup" /\ j' = j /\ n' = n /\ o' = None /\ UNCHANGED last
Backup == /\ pc = "backup" /\ pc' = "install"
          /\ j' = None /\ n' = n /\ o' = j /\ UNCHANGED last
Publish == /\ pc = "install" /\ (replace \/ j = None)
           /\ pc' = IF o = None THEN "ready" ELSE "cleanup"
           /\ j' = n /\ n' = None /\ o' = o /\ last' = n
Cleanup == /\ pc = "cleanup" /\ pc' = "ready"
           /\ j' = j /\ n' = n /\ o' = None /\ UNCHANGED last

Next == /\ UNCHANGED replace
        /\ (Crash \/ Probe \/ Restore \/ Start \/ Finish \/ Collision
            \/ Backup \/ Publish \/ Cleanup)
Safe == /\ last \in Versions \cup {None}
        /\ (IF j = None THEN o ELSE j) = last
        /\ (pc = "ready" => j = last)
=============================================================================
