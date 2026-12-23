#!/usr/bin/env bats

@test "works" {
  run sh "$BATS_TEST_DIRNAME/../../greet.sh" Ada
  [ "$output" = "Hello, Ada!" ]
}

@test "doesn't greet nobody" {
  run sh "$BATS_TEST_DIRNAME/../../greet.sh"
  [ "$status" -ne 0 ]
}
