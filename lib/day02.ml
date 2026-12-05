type color = R | O | Y | G | B | V

let part1 (input : string) : string =
    let input = String.trim input in
    let list = List.init (String.length input ) (String.get input) in
    let of_char c : (color, string) result =
      match c with
      | 'r' -> Ok R | 'o' -> Ok O | 'y' -> Ok Y
      | 'g' -> Ok G | 'b' -> Ok B | 'v' -> Ok V
      | _ -> Error (Printf.sprintf "unknown color %c" c) in
    let parsed_list =
      List.map (function Ok c -> c | Error e -> failwith e)
        (List.map of_char list) in
    let init_sum = 0 in
    let init_pos = 0 in 
    let out = List.fold_left (fun (pos,sum) elem  ->
        let to_look = match elem with
            | R -> 0
            | O -> 1
            | Y -> 2
            | G -> 3
            | B -> 4
            | V -> 5
         in
        let diff = match (to_look,pos) with
            | (x,y) when x=y -> 6
            | _ -> (6 + to_look -pos) mod 6 in
            (to_look,sum + diff)
    ) (init_pos,init_sum) parsed_list in 
    string_of_int (snd out)
let part2 (input : string) : string =
    input
