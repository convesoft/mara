; Tests: functions with an attribute whose path ends in `test`, with any attributes and comments
; between that attribute and the function.
((attribute_item
    (attribute
      [
        (identifier) @_attribute
        (scoped_identifier name: (identifier) @_attribute)
      ]))
  .
  [
    (attribute_item)
    (line_comment)
    (block_comment)
  ]*
  .
  (function_item name: (identifier) @test.name) @test.definition
  (#eq? @_attribute "test"))

; Modules around tests.
(mod_item
  name: (identifier) @namespace.name
  body: (declaration_list)) @namespace.definition
