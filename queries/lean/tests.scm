; Tests of LSpec 3 in Lean 4: the terms that name a test, such as `it "adds" do …`, and the groups
; around them. A name is the text of a plain title, else the title as source writes it.
; `@test.derived` marks a title that Lean computes or that has an escape.
;
; The grammar puts the words of a term side by side in the node that holds it, and has one node for
; a string with its quotes.

((_ (identifier) @_callee . (string) @test.name) @test.definition
  (#match? @_callee "^(LSpec\\.)?(it|itBool|itCheck|itThunk|xit|xitThunk|test|prop|propWith|propThunk|xprop|xpropThunk)$")
  (#not-match? @test.name "\\\\")
  (#set! test.name.quoted))

((_ (identifier) @_callee . (string) @test.name @test.derived) @test.definition
  (#match? @_callee "^(LSpec\\.)?(it|itBool|itCheck|itThunk|xit|xitThunk|test|prop|propWith|propThunk|xprop|xpropThunk)$")
  (#match? @test.name "\\\\"))

((_
    (identifier) @_callee
    .
    [(interpolated_string) (raw_string)] @test.name @test.derived) @test.definition
  (#match? @_callee "^(LSpec\\.)?(it|itBool|itCheck|itThunk|xit|xitThunk|test|prop|propWith|propThunk|xprop|xpropThunk)$"))

; Other functions can be called `test` too.
((_
    (identifier) @_callee
    .
    [(paren) (identifier)] @test.name @test.derived) @test.definition
  (#match? @_callee "^(LSpec\\.)?(it|itBool|itCheck|itThunk|xit|xitThunk|prop|propWith|propThunk|xprop|xpropThunk)$"))

((_ (identifier) @_callee . (string) @namespace.name) @namespace.definition
  (#match? @_callee "^(LSpec\\.)?(describe|context|group)$")
  (#not-match? @namespace.name "\\\\")
  (#set! namespace.name.quoted))

((_ (identifier) @_callee . (string) @namespace.name) @namespace.definition
  (#match? @_callee "^(LSpec\\.)?(describe|context|group)$")
  (#match? @namespace.name "\\\\"))

((_
    (identifier) @_callee
    .
    [(interpolated_string) (raw_string) (paren) (identifier)] @namespace.name)
    @namespace.definition
  (#match? @_callee "^(LSpec\\.)?(describe|context|group)$"))
