-- A maze.
local Maze = {}

--- Dig a tunnel.
function carve(depth)
  local steps = depth + 1
  return steps
end

function Maze.run()
  return carve(2)
end

return Maze
