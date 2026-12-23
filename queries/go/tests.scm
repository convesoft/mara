; Tests of `go test`, with the names and signatures that cmd/go takes: no lowercase letter follows
; the prefix, and there is one parameter, no result and no type parameter. The parameter tells a test
; from `TestMain`, which takes a `*testing.M`. Its package can have another name in the file, so only
; the type counts.
((function_declaration
  name: (identifier) @test.name
  !type_parameters
  !result
  parameters: (parameter_list
    .
    (parameter_declaration
      .
      name: (identifier)?
      .
      type: (pointer_type
        [
          (type_identifier) @_type
          (qualified_type name: (type_identifier) @_type)
        ]))
    .)) @test.definition
  (#match? @test.name "^Test(\\P{Ll}|$)")
  (#eq? @_type "T"))

((function_declaration
  name: (identifier) @test.name
  !type_parameters
  !result
  parameters: (parameter_list
    .
    (parameter_declaration
      .
      name: (identifier)?
      .
      type: (pointer_type
        [
          (type_identifier) @_type
          (qualified_type name: (type_identifier) @_type)
        ]))
    .)) @test.definition
  (#match? @test.name "^Fuzz(\\P{Ll}|$)")
  (#eq? @_type "F"))

; Examples. `go test` only compiles one without a comment on its output.
((function_declaration
  name: (identifier) @test.name
  !type_parameters
  !result
  parameters: (parameter_list) @_parameters
  body: (block
    (comment) @_output)) @test.definition
  (#match? @test.name "^Example(\\P{Ll}|$)")
  (#eq? @_parameters "()")
  (#match? @_output "^/[/*]\\s*(?i:(unordered )?output:)"))
