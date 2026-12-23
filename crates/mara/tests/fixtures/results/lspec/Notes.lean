import LSpec

open LSpec LSpec.Prop

namespace Tests.Notes

-- @mara verifies REQ-THEOREM
theorem adds_two : 2 + 2 = 4 := rfl

def notes : Spec := do
  -- @mara verifies REQ-GROUP
  describe "Notes" do
    describe "save" do
      -- @mara verifies REQ-SAVE
      it "keeps the text" do
        IO.println "✓ printed (0 ms)"
        shouldBe (2 + 2) 4

      -- @mara verifies REQ-SAVE-BOOL
      itBool "counts: one" ((1 + 2) + 3 == 1 + (2 + 3))

      -- @mara verifies REQ-SAVE-PROPERTY
      prop "keeps the order" fun (a b : Nat) =>
        a + b == b + a

      -- @mara verifies REQ-SAVE-FAILS
      it "fails: with a colon" do
        IO.println "\x1b[32m✓\x1b[0m keeps the text \x1b[2m(0 ms)\x1b[0m"
        fail "first line\nsecond line: 5"

    describe "delete" do
      -- @mara verifies REQ-DELETE
      it "keeps the text" <| shouldBe (2 * 2) 5

      -- @mara verifies REQ-DELETE-LATER
      xit "later" do
        pending

      -- @mara verifies REQ-DELETE-PENDS
      it "pends" do pendingWith "why (not)"

      -- @mara verifies REQ-DELETE-PROPERTY
      propWith "is small" { numTests := 50 } fun (a : Nat) => Nat.blt a 5

  describe "Repeated" do
    -- @mara verifies REQ-REPEATED
    it "same" do expect true
    it "same" do expect true
    for n in [1, 2] do
      -- @mara verifies REQ-LOOP
      it "in a loop" do shouldBe n 1

  withTag "slow" do
    -- @mara verifies REQ-TOP
    it "outside every group" do expect true

/-- The report cannot tell these titles from each other. -/
def titles : Spec := do
  describe "Computed" do
    -- @mara verifies REQ-PLAIN-BESIDE-COMPUTED
    it "case 1" do expect true
    for n in [2, 3] do
      -- @mara verifies REQ-COMPUTED
      it s!"case {n}" do expect true
  describe "Escaped" do
    -- @mara verifies REQ-ESCAPED
    it "say \"hello\"" do expect true

def reused : Spec := do
  -- @mara verifies REQ-REUSED
  it "in another group" do expect true

/-- `main` does not run this one. -/
def forgotten : Spec := do
  describe "Forgotten" do
    -- @mara verifies REQ-FORGOTTEN
    it "never runs" do expect true

end Tests.Notes
