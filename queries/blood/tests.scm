; Tests of Blood: `test "title" { … }` and the property tests, `prop "title" (n: u64) { … }`, also
; with attributes and parameters. The name is the title as source writes it. Blood reads no
; interpolation in a title, but it decodes escapes, so its report has `"` for `\"` and `$` for `$$`.
;
; A `namespace` is a statement that holds nothing, so a test has no suite here.

((test_item name: (string) @test.name) @test.definition
  (#set! test.name.quoted))
