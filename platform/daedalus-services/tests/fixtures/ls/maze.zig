const std = @import("std");

/// A maze.
const Maze = struct {
    width: u32,
};

/// Dig a tunnel.
fn carve(depth: u32) u32 {
    const steps = depth + 1;
    return steps;
}

pub fn main() void {
    _ = carve(2);
}
