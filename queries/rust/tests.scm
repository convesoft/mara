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

; Modules whose file is not where Rust looks for it: `#[path = "…"] mod name;`.
((attribute_item
    (attribute
      (identifier) @_path
      value: (string_literal . (string_content) @test.module.path .)))
  .
  [
    (attribute_item)
    (line_comment)
    (block_comment)
  ]*
  .
  (mod_item name: (identifier) @test.module.name !body) @test.module.definition
  (#eq? @_path "path"))
