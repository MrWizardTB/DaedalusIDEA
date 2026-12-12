defmodule Maze do
  @moduledoc "A maze."

  @doc "Dig a tunnel."
  def carve(depth) do
    steps = depth + 1
    steps
  end

  def run do
    carve(2)
  end
end
