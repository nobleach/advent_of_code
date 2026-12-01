import gleam/io
import gleam/list

import gleam/regexp
import gleam/string

import simplifile

pub fn main() -> Nil {
  let assert Ok(re) = regexp.from_string("\\s+")
  let assert Ok(contents) = simplifile.read(from: "src/input/input.txt")
  let trimmed = contents |> string.trim()
  let lines = string.split(trimmed, on: "\n")

  lines
  |> list.map(fn(s) { regexp.split(s, with: re) })
  |> list.reverse()
  |> list.transpose()
  |> echo

  io.println("foo")
}
