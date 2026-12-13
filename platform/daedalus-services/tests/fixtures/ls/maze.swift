/// A maze.
class Maze {
    var width: Int = 0

    /// Dig a tunnel.
    func carve(depth: Int) -> Int {
        let steps = depth + 1
        return steps
    }

    func run() {
        carve(depth: 2)
    }
}
