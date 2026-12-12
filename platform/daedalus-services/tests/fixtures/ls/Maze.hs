module Maze where

-- | A maze.
data Maze = Maze { width :: Int }

-- | Dig a tunnel.
carve :: Int -> Int
carve depth =
  let steps = depth + 1
  in steps

run :: Int
run = carve 2
