; Tests of Vitest: calls of `test` and `it`, with modifiers such as `test.skip`, and the suites
; around them. A name is the text of a plain title, else the title as source writes it.
; `@test.derived` marks a test whose cases can have other names. The JavaScript query has
; the same patterns, without the expressions that only TypeScript has.

((call_expression
  function: (_) @_callee
  arguments: (arguments
    .
    [
      (string . (string_fragment) @test.name .)
      (template_string . (string_fragment) @test.name .)
      (string (escape_sequence)) @test.name @test.derived
      (template_string [(escape_sequence) (template_substitution)]) @test.name @test.derived
      [
        (identifier)
        (member_expression)
        (subscript_expression)
        (call_expression)
        (binary_expression)
        (ternary_expression)
        (assignment_expression)
        (await_expression)
        (new_expression)
        (parenthesized_expression)
        (unary_expression)
        (yield_expression)
        (as_expression)
        (non_null_expression)
        (satisfies_expression)
        (type_assertion)
      ] @test.name @test.derived
    ])) @test.definition
  (#match? @_callee "^(test|it)(\\s*\\.\\s*(only|skip|todo|fails|concurrent|sequential)|\\s*\\.\\s*(skipIf|runIf)\\s*\\([\\s\\S]*\\))*$"))

; Tests with a table, whose values Vitest puts into the title: `test.each(table)("adds %i", …)`.
((call_expression
  function: (call_expression) @_callee @test.derived
  arguments: (arguments
    .
    [
      (string . (string_fragment) @test.name .)
      (template_string . (string_fragment) @test.name .)
      (string (escape_sequence)) @test.name
      (template_string [(escape_sequence) (template_substitution)]) @test.name
      [
        (identifier)
        (member_expression)
        (subscript_expression)
        (call_expression)
        (binary_expression)
        (ternary_expression)
        (assignment_expression)
        (await_expression)
        (new_expression)
        (parenthesized_expression)
        (unary_expression)
        (yield_expression)
        (as_expression)
        (non_null_expression)
        (satisfies_expression)
        (type_assertion)
      ] @test.name
    ])) @test.definition
  (#match? @_callee "^(test|it)\\s*\\.[\\s\\S]*\\b(each|for)\\s*(<[\\s\\S]*>\\s*)?[(`][\\s\\S]*[)`]$"))

((call_expression
  function: (_) @_callee
  arguments: (arguments
    .
    [
      (string . (string_fragment) @namespace.name .)
      (template_string . (string_fragment) @namespace.name .)
      (string (escape_sequence)) @namespace.name
      (template_string [(escape_sequence) (template_substitution)]) @namespace.name
      [
        (identifier)
        (member_expression)
        (subscript_expression)
        (call_expression)
        (binary_expression)
        (ternary_expression)
        (assignment_expression)
        (await_expression)
        (new_expression)
        (parenthesized_expression)
        (unary_expression)
        (yield_expression)
        (as_expression)
        (non_null_expression)
        (satisfies_expression)
        (type_assertion)
      ] @namespace.name
    ])) @namespace.definition
  (#match? @_callee "^(describe|suite)(\\s*\\.\\s*(only|skip|todo|concurrent|sequential|shuffle)|\\s*\\.\\s*(skipIf|runIf|each|for)\\s*(<[\\s\\S]*>\\s*)?[(`][\\s\\S]*[)`])*$"))
