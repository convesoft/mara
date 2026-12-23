import LSpec
import Tests.Notes

open LSpec

def main (args : List String) : IO UInt32 :=
  lspecMain (do Tests.Notes.notes; Tests.Notes.titles; describe "Reused" Tests.Notes.reused) args
