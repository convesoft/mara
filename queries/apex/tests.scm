; Tests of Apex: methods with `@IsTest`, or with the older modifier `testMethod`, in a class. Apex
; ignores case, and the grammar does so for keywords only. A method with `@TestSetup` is no test.

((method_declaration
  (modifiers
    (annotation name: (identifier) @_annotation))
  name: (identifier) @test.name) @test.definition
  (#match? @_annotation "^[iI][sS][tT][eE][sS][tT]$"))

(method_declaration
  (modifiers
    (modifier (testMethod)))
  name: (identifier) @test.name) @test.definition

; Classes around tests.
(class_declaration
  name: (identifier) @namespace.name) @namespace.definition
