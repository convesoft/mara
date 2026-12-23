; Tests of LSpec 3 in Lean 4: the calls that name a test, such as `it "adds" do …`, and the groups
; around them. A plain title is the name. Of a title that Lean computes or that has an escape, the
; name is the call, as `it s!"adds {n}"`, so that it is not taken for a plain title.
;
; The grammar puts the words of a term side by side in the node that holds it. A call starts that
; node or follows `<|`, `$` or `=>`, so that `shouldBe it "adds"` is none.
;
; The condition on `@_before` holds for a match without that capture.

(([
    (_ . (identifier) @_callee . (string) @test.name)
    (_ [(operator) "=>"] @_before . (identifier) @_callee . (string) @test.name)
  ] @test.definition)
  (#match? @_callee "^(LSpec\\.)?(it|itBool|itCheck|itThunk|xit|xitThunk|test|prop|propWith|propThunk|xprop|xpropThunk)$")
  (#match? @_before "^(<\\||\\$|=>)$")
  (#not-match? @test.name "\\\\")
  (#set! test.name.quoted))

(([
    (_
      . (identifier) @_callee @test.name @test.derived
      . [(string) @_escaped (interpolated_string) (raw_string)] @test.name)
    (_
      [(operator) "=>"] @_before
      . (identifier) @_callee @test.name @test.derived
      . [(string) @_escaped (interpolated_string) (raw_string)] @test.name)
  ] @test.definition)
  (#match? @_callee "^(LSpec\\.)?(it|itBool|itCheck|itThunk|xit|xitThunk|test|prop|propWith|propThunk|xprop|xpropThunk)$")
  (#match? @_before "^(<\\||\\$|=>)$")
  (#match? @_escaped "\\\\"))

; Other functions can be called `test` too.
(([
    (_
      . (identifier) @_callee @test.name @test.derived
      . [(paren) (identifier)] @test.name)
    (_
      [(operator) "=>"] @_before
      . (identifier) @_callee @test.name @test.derived
      . [(paren) (identifier)] @test.name)
  ] @test.definition)
  (#match? @_callee "^(LSpec\\.)?(it|itBool|itCheck|itThunk|xit|xitThunk|prop|propWith|propThunk|xprop|xpropThunk)$")
  (#match? @_before "^(<\\||\\$|=>)$"))

; The names of groups are joined with `::`. A name that makes the joined text ambiguous counts as a
; computed one. A group with an empty name is no group in a report either.
(([
    (_ . (identifier) @_callee . (string) @namespace.name)
    (_ [(operator) "=>" ","] @_before . (identifier) @_callee . (string) @namespace.name)
  ] @namespace.definition)
  (#match? @_callee "^(LSpec\\.)?(describe|context|group)$")
  (#match? @_before "^(<\\||\\$|=>|,)$")
  (#not-match? @namespace.name "\\\\|::|^\":|^\"\"$")
  (#set! namespace.name.quoted))

(([
    (_
      . (identifier) @_callee @namespace.name
      . [(string) @_escaped (interpolated_string) (raw_string) (paren) (identifier)] @namespace.name)
    (_
      [(operator) "=>" ","] @_before
      . (identifier) @_callee @namespace.name
      . [(string) @_escaped (interpolated_string) (raw_string) (paren) (identifier)] @namespace.name)
  ] @namespace.definition)
  (#match? @_callee "^(LSpec\\.)?(describe|context|group)$")
  (#match? @_before "^(<\\||\\$|=>|,)$")
  (#match? @_escaped "\\\\|::|^\":"))

; Lean runs these when it builds the file, and types call nothing.
[(hash_command) (type)] @test.excluded
