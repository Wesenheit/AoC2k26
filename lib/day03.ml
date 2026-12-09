type t = { size : int; rows : string array }

let of_string (input : string) : t =
  let rows =
    input |> String.split_on_char '\n' |> List.filter (fun l -> l <> "")
    |> Array.of_list
  in
  let height = Array.length rows in
  let size = if height = 0 then 0 else String.length rows.(0) in
  { size; rows }

let coords_of_char (grid : t) (c : char) : (int * int) list =
  let acc = ref [] in
  Array.iteri
    (fun y row ->
      String.iteri
        (fun x ch -> if ch = c then acc := (x, y) :: !acc)
        row)
    grid.rows;
  List.rev !acc

let hashes (input : string) : (int * int) list =
  coords_of_char (of_string input) '#'

let squares (input : string) : ((int * int) * (int * int) * (int * int) * (int * int)) list =
  let pts = hashes input in
  let by_x : (int, int list) Hashtbl.t = Hashtbl.create 16 in
  List.iter
    (fun (x, y) ->
      let ys = Hashtbl.find_opt by_x x |> Option.value ~default:[] in
      Hashtbl.replace by_x x (y :: ys))
    pts;
  let seen : ((int * int) * int, unit) Hashtbl.t = Hashtbl.create 64 in
  let found = ref [] in
  List.iter
    (fun (x, y) ->
      let ys = Hashtbl.find_opt by_x x |> Option.value ~default:[] in
      List.iter
        (fun y' ->
          let d = y' - y in
          if d > 0 then
            List.iter
              (fun s ->
                let x' = x + s * d in
                if List.mem (x', y) pts && List.mem (x', y') pts then
                  let key = ((min x x', min y y'), abs (x' - x)) in
                  if not (Hashtbl.mem seen key) then begin
                    Hashtbl.replace seen key ();
                    found := ((x, y), (x', y), (x, y'), (x', y')) :: !found
                  end)
              [ 1; -1 ])
        ys)
    pts;
  List.rev !found

let add_coord table x coord =
  let existing = Hashtbl.find_opt table x |> Option.value ~default:[] in
  Hashtbl.replace table x (coord :: existing)

let part1 (input : string) : string =
  string_of_int (List.length (squares input))
  

let part2 (_input : string) : string =
  "not implemented"
