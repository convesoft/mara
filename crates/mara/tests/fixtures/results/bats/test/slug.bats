#!/usr/bin/env bats
# Bash's script. `works` is a title of posix/greet.bats too.

setup() {
  script="$BATS_TEST_DIRNAME/../slug.bash"
}

@test "works" {
  run bash "$script" Two Words
  [ "$status" -eq 0 ]
  [ "$output" = "two-words" ]
}

@test 'fails & says "why"' {
  run bash "$script"
  [ "$status" -eq 0 ]
}

@test "explains missing words" {
  run bash "$script"
  [ "$output" = "give a word" ]
}

@test "skipped here" {
  skip "needs a newer Bash"
}

@test "with $BATS_TEST_FILENAME" {
  true
}

lists_nothing() { # @test
  [ -z "$(bash "$script")" ]
}

@test "passes on the second try" {
  BATS_TEST_RETRIES=1
  [ "$BATS_TEST_TRY_NUMBER" -eq 2 ]
}
