type stats = {
  best_1 : string;
  count_1 : int;
  best_2 : string;
  count_2 : int;
  best_3 : string;
  count_3 : int;
}

let part1 (input : string) : string =
  let most_freq_map : (string, int) Hashtbl.t = Hashtbl.create 17 in
  let elements = String.split_on_char '\n' input in
  let _ =
    List.fold_left
      (fun map element ->
        let count = try Hashtbl.find map element with Not_found -> 0 in
        Hashtbl.replace map element (count + 1);
        map)
      most_freq_map
      elements
  in
  let empty_stats =
    { best_1 = ""; count_1 = 0; best_2 = ""; count_2 = 0; best_3 = ""; count_3 = 0 }
  in
  let result =
    Hashtbl.fold
      (fun key count s ->
        if count > s.count_1 then
          { best_1 = key; count_1 = count;
            best_2 = s.best_1; count_2 = s.count_1;
            best_3 = s.best_2; count_3 = s.count_2 }
        else if count > s.count_2 then
          { s with best_2 = key; count_2 = count;
                   best_3 = s.best_2; count_3 = s.count_2 }
        else if count > s.count_3 then
          { s with best_3 = key; count_3 = count }
        else s)
      most_freq_map
      empty_stats
  in
  let out = int_of_string result.best_1 *
            int_of_string result.best_2 *
            int_of_string result.best_3 in
  string_of_int out

let part2 (input : string) : string =
  let least_freq_map : (string, int) Hashtbl.t = Hashtbl.create 17 in
  let elements = String.split_on_char '\n' input in
  let _ =
    List.fold_left
      (fun map element ->
        match element with
        | "" -> map
        | _ -> 
          let count = try Hashtbl.find map element with Not_found -> 0 in
          Hashtbl.replace map element (count + 1);
        map)
      least_freq_map
      elements
  in
  let empty_stats =
    { best_1 = ""; count_1 = List.length elements;
      best_2 = ""; count_2 = List.length elements;
      best_3 = ""; count_3 = List.length elements }
  in
  let result =
    Hashtbl.fold
      (fun key count s ->
        if count < s.count_1 then
          { best_1 = key; count_1 = count;
            best_2 = s.best_1; count_2 = s.count_1;
            best_3 = s.best_2; count_3 = s.count_2 }
        else if count < s.count_2 then
          { s with best_2 = key; count_2 = count;
                   best_3 = s.best_2; count_3 = s.count_2 }
        else if count < s.count_3 then
          { s with best_3 = key; count_3 = count }
        else s)
      least_freq_map
      empty_stats
  in
  
  let out = int_of_string result.best_1 *
            int_of_string result.best_2 *
            int_of_string result.best_3 in
  string_of_int out
  
