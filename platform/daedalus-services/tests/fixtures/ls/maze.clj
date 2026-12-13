(ns maze.core)

;; A maze.
(defrecord Maze [width])

(defn carve
  "Dig a tunnel."
  [depth]
  (let [steps (+ depth 1)]
    steps))

(defn run []
  (carve 2))
