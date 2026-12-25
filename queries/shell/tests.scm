; Tests of Bats: `@test "title" { … }`, and functions marked `name() { # @test`.
;
; For the bash grammar, the first line of an `@test` block is a command with the title and `{` as its
; arguments, the lines of its body are commands beside it, and `}` is one more. So a test is the
; word `@test`. With an `@test.open`, Mara extends it to a `@test.close` on the same line, or else to
; the one that starts the first later line that is not blank and not indented deeper than the test.
; Without such a close, or when a later line up to and including that one holds the text `@test`, the
; test keeps its own lines.
;
; The grammar also misreads some bodies: with a redirection between one `[ … ]` and another, it takes
; the lines from the first to the second, and an `@test` among them, for the words of one command.
; The patterns with `(_ … )` find those tests, whatever holds the words. As Bats, they take a word
; only where it starts a line (`line.start`): `echo @test "x" {` is no test.
;
; A title is plain when Bash expands nothing in it, since Bats reports it expanded. Its quotes are
; no part of the name (`test.name.quoted`).

((command
  name: (command_name (word) @test.definition)
  .
  argument: [(string) (raw_string)] @test.name
  .
  argument: (word) @test.open)
  (#eq? @test.definition "@test")
  (#set! line.start)
  (#match? @test.name "^(\"[^\"\\\\`$\\n]+\"|'[^\"\\\\`$\\n]+')$")
  (#set! test.name.quoted)
  (#match? @test.open "^\\{"))

((_
  (word) @test.definition
  .
  [(string) (raw_string)] @test.name
  .
  (word) @test.open)
  (#eq? @test.definition "@test")
  (#set! line.start)
  (#match? @test.name "^(\"[^\"\\\\`$\\n]+\"|'[^\"\\\\`$\\n]+')$")
  (#set! test.name.quoted)
  (#match? @test.open "^\\{"))

((command
  name: (command_name (word) @test.definition)
  .
  argument: [(word) (number)] @test.name
  .
  argument: (word) @test.open)
  (#eq? @test.definition "@test")
  (#set! line.start)
  (#match? @test.name "^[^\"'\\\\`$\\s]+$")
  (#match? @test.open "^\\{"))

((_
  (word) @test.definition
  .
  [(word) (number)] @test.name
  .
  (word) @test.open)
  (#eq? @test.definition "@test")
  (#set! line.start)
  (#match? @test.name "^[^\"'\\\\`$\\s]+$")
  (#match? @test.open "^\\{"))

; A title that Bash expands, or that has quotes in it. Its cases can have another name.
((command
  name: (command_name (word) @test.definition)
  .
  argument: (_) @test.name @test.derived
  .
  argument: (word) @test.open)
  (#eq? @test.definition "@test")
  (#set! line.start)
  (#not-match? @test.name "^(\"[^\"\\\\`$\\n]+\"|'[^\"\\\\`$\\n]+'|[^\"'\\\\`$\\s]+)$")
  (#match? @test.open "^\\{"))

((_
  (word) @test.definition
  .
  (_) @test.name @test.derived
  .
  (word) @test.open)
  (#eq? @test.definition "@test")
  (#set! line.start)
  (#not-match? @test.name "^(\"[^\"\\\\`$\\n]+\"|'[^\"\\\\`$\\n]+'|[^\"'\\\\`$\\s]+)$")
  (#match? @test.open "^\\{"))

; The end of a body: `}` as a command, or misread as one more word of an earlier command, on a line
; of its own or as the last line of a word.
((command_name (word) @test.close)
  (#eq? @test.close "}"))
((word) @test.close
  (#eq? @test.close "}")
  (#set! line.start))
((word) @test.close
  (#match? @test.close "\\n[ \\t]*\\}$"))

((function_definition
  name: (word) @test.name) @test.definition
  (#set! line.start)
  (#match? @test.definition "^[^\\n]*[ \\t]\\{[ \\t]+#[ \\t]*@test[ \\t]*\\r?\\n"))
