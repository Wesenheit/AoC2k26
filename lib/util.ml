let read_file path =
  let ic = In_channel.open_bin path in
  let n = In_channel.length ic |> Int64.to_int in
  let s = really_input_string ic n in
  In_channel.close ic;
  s

(** Read the puzzle input for a given day, e.g. read_input 1 = input/01.txt *)
let read_input day =
  read_file (Printf.sprintf "input/%02d.txt" day)
