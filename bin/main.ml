let usage () =
  prerr_endline "usage: main <day> [part]";
  exit 1

let () =
  match Array.to_list Sys.argv with
  | [ _; day_s ] -> (
    let day = int_of_string_opt day_s |> Option.value ~default:0 in
    if day < 1 || day > 25 then usage ();
    (* Add a case per day as you solve it, e.g.:
       | 1 -> Day01.solve (Util.read_input 1) *)
    match day with
    | _ -> Printf.printf "day %02d: not implemented yet\n" day
  )
  | _ -> usage ()
