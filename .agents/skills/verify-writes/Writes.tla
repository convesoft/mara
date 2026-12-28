------------------------------- MODULE Writes -------------------------------
(* The write procedure of docs/authoring/writes.mara.md, as `WriteLock::take` and `apply` in      *)
(* crates/mara/src/write.rs run it. Mover moves an item from Src to Dst, which takes two files.   *)
(* Adder adds a note to Src and to Dst. An outside editor, which ignores the lock, saves a file   *)
(* once, and any writer can end at any step.                                                      *)
EXTENDS Naturals, Sequences

CONSTANTS
    Locks,        \* A writer holds the lock from before it loads until it ends.
    ChecksAll,    \* It checks every target before its first rename.
    Rechecks,     \* It checks each target again just before the rename.
    AddsFirst     \* A move writes the destination before it removes the item from the source.

Writers == {"mover", "adder"}
Files == {"src", "dst"}

VARIABLES
    disk,      \* What each file holds, as a set of marks.
    lock,      \* The holder of the write lock, or "free".
    pc,        \* The next step of each writer, or how it ended.
    basis,     \* What each writer loaded.
    done,      \* How many files each writer has replaced.
    early,     \* An outside save came between a writer's load and its check of every target.
    saved      \* The outside save: "none", the file while its mark must stay, or "excused".

vars == <<disk, lock, pc, basis, done, early, saved>>

Order(w) == IF w = "mover" /\ ~AddsFirst THEN <<"src", "dst">> ELSE <<"dst", "src">>
Ended == {"finished", "refused", "stopped", "killed"}
Target(w) == Order(w)[done[w] + 1]

(* What the edit of a writer makes of a file, computed from what it loaded. *)
Edited(w, f) ==
    IF w = "adder" THEN basis[w][f] \cup {"note"}
    ELSE IF f = "dst" THEN basis[w][f] \cup {"item"}
    ELSE basis[w][f] \ {"item"}

Init ==
    /\ disk = [f \in Files |-> IF f = "src" THEN {"item"} ELSE {}]
    /\ lock = "free"
    /\ pc = [w \in Writers |-> "take"]
    /\ basis = [w \in Writers |-> [f \in Files |-> {}]]
    /\ done = [w \in Writers |-> 0]
    /\ early = [w \in Writers |-> FALSE]
    /\ saved = "none"

Step(w, from, to) == pc[w] = from /\ pc' = [pc EXCEPT ![w] = to]
Release(w) == lock' = IF lock = w THEN "free" ELSE lock

(* WriteLock::take *)
Take(w) ==
    /\ Step(w, "take", "load")
    /\ IF Locks THEN lock = "free" /\ lock' = w ELSE UNCHANGED lock
    /\ UNCHANGED <<disk, basis, done, early, saved>>

(* The caller loads its inputs and computes the edit. *)
Load(w) ==
    /\ Step(w, "load", "check")
    /\ basis' = [basis EXCEPT ![w] = disk]
    /\ UNCHANGED <<disk, lock, done, early, saved>>

(* The first loop of `apply`. *)
CheckAll(w) ==
    /\ pc[w] = "check"
    /\ IF ChecksAll /\ disk /= basis[w]
       THEN Step(w, "check", "refused") /\ Release(w)
       ELSE Step(w, "check", "recheck") /\ UNCHANGED lock
    /\ UNCHANGED <<disk, basis, done, early, saved>>

(* `Target::replace`, up to its last check. The temporary file is no input, so it is left out. *)
Recheck(w) ==
    /\ pc[w] = "recheck"
    /\ IF Rechecks /\ disk[Target(w)] /= basis[w][Target(w)]
       THEN /\ Step(w, "recheck", IF done[w] = 0 THEN "refused" ELSE "stopped")
            /\ Release(w)
       ELSE Step(w, "recheck", "rename") /\ UNCHANGED lock
    /\ UNCHANGED <<disk, basis, done, early, saved>>

(* The rename, which replaces the file at once. *)
Rename(w) ==
    /\ pc[w] = "rename"
    /\ disk' = [disk EXCEPT ![Target(w)] = Edited(w, Target(w))]
    /\ done' = [done EXCEPT ![w] = @ + 1]
    /\ IF done[w] = 1
       THEN Step(w, "rename", "finished") /\ Release(w)
       ELSE Step(w, "rename", "recheck") /\ UNCHANGED lock
    /\ UNCHANGED <<basis, early, saved>>

(* SIGKILL or a power cut. The system releases the lock. *)
Kill(w) ==
    /\ pc[w] \notin Ended
    /\ pc' = [pc EXCEPT ![w] = "killed"]
    /\ Release(w)
    /\ UNCHANGED <<disk, basis, done, early, saved>>

(* An editor saves a file with a mark of its own. The documented gap excuses one save: between    *)
(* the last check of a file and its rename nothing can notice it.                                 *)
Save(f) ==
    /\ saved = "none"
    /\ disk' = [disk EXCEPT ![f] = @ \cup {"saved"}]
    /\ early' = [w \in Writers |-> early[w] \/ pc[w] = "check"]
    /\ saved' = IF \E w \in Writers : pc[w] = "rename" /\ Target(w) = f THEN "excused" ELSE f
    /\ UNCHANGED <<lock, pc, basis, done>>

Next ==
    \/ \E w \in Writers :
        Take(w) \/ Load(w) \/ CheckAll(w) \/ Recheck(w) \/ Rename(w) \/ Kill(w)
    \/ \E f \in Files : Save(f)
    \/ (\A w \in Writers : pc[w] \in Ended) /\ UNCHANGED vars

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
\* The model of ADR-WRITE-MODEL. SKILL.md names the requirement behind each invariant. The markers
\* of those requirements stay on the tests, because no test runner reports this check.
\* @mara verifies ADR-WRITE-MODEL
ItemKept == \E f \in Files : "item" \in disk[f]

EditsKept ==
    /\ pc["adder"] = "finished" => \A f \in Files : "note" \in disk[f]
    /\ pc["mover"] = "finished" => "item" \in disk["dst"] /\ "item" \notin disk["src"]

EarlyChangeRefused == \A w \in Writers : early[w] => done[w] = 0

(* The last check of a file guards an outside save up to the documented gap. *)
SaveKept == saved \in Files => "saved" \in disk[saved]
=============================================================================
