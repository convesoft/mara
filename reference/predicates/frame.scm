; Frame for one predicate, é.
((decorated_definition
  (decorator (identifier) @many)*
  definition: (function_definition name: (identifier) @one return_type: (type)? @maybe)) @definition.function
 {P})

((function_definition name: (identifier) @one return_type: (type)? @maybe) @definition.function
 {P})
