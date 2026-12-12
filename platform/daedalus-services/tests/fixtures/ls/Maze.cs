namespace Demo
{
    /// A maze.
    class Maze
    {
        int width;

        /// Dig a tunnel.
        public int carve(int depth)
        {
            var steps = depth + 1;
            return steps;
        }

        public void Run()
        {
            carve(2);
        }
    }
}
