; Tests of pytest with its default names: functions whose name starts with `test`, at the top level of
; a module or of a test class, or in an `if` there. A test class has a name that starts with `Test`,
; or a base class, which can be `unittest.TestCase`. A function inside another function is no test,
; nor is a fixture.
;
; `@test.definition` is the function without its decorators, as in `tags.scm`, so that a marker above
; them belongs to the test.

((module
  [
    (function_definition name: (identifier) @test.name) @test.definition
    (decorated_definition
      .
      (decorator) @_decorator
      .
      [(decorator) (comment)]* @_decorator
      .
      definition: (function_definition name: (identifier) @test.name) @test.definition)
    (if_statement
      [
        (block
          [
            (function_definition name: (identifier) @test.name) @test.definition
            (decorated_definition
              .
              (decorator) @_decorator
              .
              [(decorator) (comment)]* @_decorator
              .
              definition: (function_definition name: (identifier) @test.name) @test.definition)
          ])
        (_
          (block
            [
              (function_definition name: (identifier) @test.name) @test.definition
              (decorated_definition
                .
                (decorator) @_decorator
                .
                [(decorator) (comment)]* @_decorator
                .
                definition: (function_definition name: (identifier) @test.name) @test.definition)
            ]))
      ])
  ])
  (#match? @test.name "^test")
  (#not-match? @_decorator "^@\\s*([\\w.]*\\.)?(fixture|yield_fixture)\\b"))

((class_definition
  [
    name: (identifier) @_class
    superclasses: (argument_list [(identifier) (attribute) (call) (subscript)]) @_class
  ]
  body: (block
    [
      (function_definition name: (identifier) @test.name) @test.definition
      (decorated_definition
        .
        (decorator) @_decorator
        .
        [(decorator) (comment)]* @_decorator
        .
        definition: (function_definition name: (identifier) @test.name) @test.definition)
      (if_statement
        [
          (block
            [
              (function_definition name: (identifier) @test.name) @test.definition
              (decorated_definition
                .
                (decorator) @_decorator
                .
                [(decorator) (comment)]* @_decorator
                .
                definition: (function_definition name: (identifier) @test.name) @test.definition)
            ])
          (_
            (block
              [
                (function_definition name: (identifier) @test.name) @test.definition
                (decorated_definition
                  .
                  (decorator) @_decorator
                  .
                  [(decorator) (comment)]* @_decorator
                  .
                  definition: (function_definition name: (identifier) @test.name) @test.definition)
              ]))
        ])
    ]))
  (#match? @_class "^(Test|\\()")
  (#match? @test.name "^test")
  (#not-match? @_decorator "^@\\s*([\\w.]*\\.)?(fixture|yield_fixture)\\b"))

; Classes around tests.
(class_definition name: (identifier) @namespace.name) @namespace.definition
