; Tests of pytest with its default names: functions whose name starts with `test`, in a module or in a
; test class. `@test.excluded` marks the nodes whose functions pytest does not collect.

((function_definition name: (identifier) @test.name) @test.definition
  (#match? @test.name "^test"))

; With its decorators, because pytest reports the line of the first one.
((decorated_definition
    definition: (function_definition name: (identifier) @test.name)) @test.definition
  (#match? @test.name "^test"))

; Functions and classes inside a function.
(function_definition body: (block) @test.excluded)

; Fixtures.
((decorated_definition (decorator) @_decorator) @test.excluded
  (#match? @_decorator "^@\\s*([\\w.]*\\.)?(fixture|yield_fixture)\\b"))

; Classes whose name does not start with `Test`, unless a base class can make them test classes, as
; `unittest.TestCase` does. No base class can follow a keyword argument.
((class_definition
    name: (identifier) @_class
    !superclasses
    body: (block) @test.excluded)
  (#not-match? @_class "^Test"))
((class_definition
    name: (identifier) @_class
    superclasses: (argument_list . (keyword_argument))
    body: (block) @test.excluded)
  (#not-match? @_class "^Test"))
((class_definition
    name: (identifier) @_class
    superclasses: (argument_list) @_bases
    body: (block) @test.excluded)
  (#not-match? @_class "^Test")
  (#match? @_bases "^\\(\\s*\\)$"))

; Classes around tests.
(class_definition name: (identifier) @namespace.name) @namespace.definition
