(** A maze. *)
type maze = { width : int }

(** Dig a tunnel. *)
let carve depth =
  let steps = depth + 1 in
  steps

let run () = carve 2
