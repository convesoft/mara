((decorated_definition
  (decorator (identifier) @many)+
  definition: (function_definition name: (identifier) @one @test.name return_type: (type)? @maybe)) @test.definition
 {P})
