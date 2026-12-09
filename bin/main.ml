let usage () =
  prerr_endline "usage: main <day> [part]";
  exit 1

let () =
  match Array.to_list Sys.argv with
  | [ _; day_s ] -> (
    let day = int_of_string_opt day_s |> Option.value ~default:0 in
    if day < 1 || day > 25 then usage ();
    match day with
    | 1 ->
      let input = Util.read_input 1 in
      Printf.printf "part 1: %s\npart 2: %s\n" (Day01.part1 input) (Day01.part2 input)
    | 2 ->
      let input = Util.read_input 2 in
      Printf.printf "part 1: %s\npart 2: %s\n" (Day02.part1 input) (Day02.part2 input)
    | 3 ->
      let input = Util.read_input 3 in
      Printf.printf "part 1: %s\npart 2: %s\n" (Day03.part1 input) (Day03.part2 input)
    | _ -> Printf.printf "day %02d: not implemented yet\n" day
  )
  | _ -> usage ()
