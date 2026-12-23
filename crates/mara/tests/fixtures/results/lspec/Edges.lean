import LSpec

open LSpec

def refused : IO Nat := throw (IO.userError "no server")

def title := "computed"
def Server := "computed"

/-- `main` does not run these. Their names are like those of cases in the report. -/
def forgotten : Spec := do
  -- @mara verifies REQ-COMPUTED-LIKE-TITLE
  it title do expect false
  -- @mara verifies REQ-COMPUTED-LIKE-GROUP
  it Server do expect false
  describe title do
    -- @mara verifies REQ-IN-COMPUTED-GROUP
    it "runs" do expect false

/-- Reports in which a name is missing, changed or like another one. -/
def edges : Spec := do
  describe "Server" do
    beforeAll refused (description := "test server") (body := fun server => do
      -- @mara verifies REQ-BEHIND-RESOURCE
      it "answers" do shouldBe (← server) 1)
    it "" do fail "✓ no title (0 ms)\n× Server/answers"
    -- @mara verifies REQ-STARTS
    it "starts" do expect true
  -- @mara verifies REQ-TITLE
  it "title" do expect true
  describe "title" do
    -- @mara verifies REQ-RUNS
    it "runs" do expect true
  describe "" do
    -- @mara verifies REQ-IN-EMPTY-GROUP
    it "in a group without a name" do expect true
  describe "a::b" do
    -- @mara verifies REQ-COLONS-JOINED
    it "same" do expect true
  describe "a" do
    describe "b" do
      -- @mara verifies REQ-COLONS-NESTED
      it "same" do expect false
  describe "two\nlines" do
    it "in\ntwo lines" do expect false
    it "waits" do pendingWith "for\n○ a server"

def main (args : List String) : IO UInt32 := lspecMain edges args
