-- A maze.
CREATE TABLE maze (
    id INTEGER PRIMARY KEY,
    width INTEGER
);

CREATE TABLE carve (
    id INTEGER PRIMARY KEY,
    depth INTEGER
);

SELECT width FROM maze;
SELECT depth FROM carve;
