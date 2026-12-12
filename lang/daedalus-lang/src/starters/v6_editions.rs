//! Starters of the Zig, Lua and Functional editions beyond the shared set
//! (Zig Program, Lua Script, LÖVE Game, Haskell (Cabal), Elixir (Mix),
//! OCaml (dune), Clojure (deps.edn)): a `zig init`-style project, a
//! Roblox place for Rojo (Luau) and a Stack project (Haskell).

use super::Starter;

pub static STARTERS: &[Starter] = &[
    Starter {
        title: "Zig Project (zig init)",
        subtitle: "Zig · build.zig · zig build run / test",
        language: "Zig",
        build: "zig build",
        default_name: "zig-project",
        files: &[
            (
                "build.zig",
                r##"const std = @import("std");

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});

    const exe = b.addExecutable(.{
        .name = "{{kebab}}",
        .root_module = b.createModule(.{
            .root_source_file = b.path("src/main.zig"),
            .target = target,
            .optimize = optimize,
        }),
    });
    b.installArtifact(exe);

    const run = b.addRunArtifact(exe);
    run.step.dependOn(b.getInstallStep());
    if (b.args) |args| run.addArgs(args);
    b.step("run", "Run the app").dependOn(&run.step);

    const tests = b.addTest(.{ .root_module = exe.root_module });
    b.step("test", "Run unit tests").dependOn(&b.addRunArtifact(tests).step);
}
"##,
            ),
            (
                "build.zig.zon",
                ".{\n    .name = .{{snake}},\n    .version = \"0.1.0\",\n    .minimum_zig_version = \"0.14.0\",\n    .paths = .{ \"build.zig\", \"build.zig.zon\", \"src\" },\n}\n",
            ),
            (
                "src/main.zig",
                r##"const std = @import("std");
const root = @import("root.zig");

pub fn main() !void {
    var buf: [128]u8 = undefined;
    std.debug.print("{s}\n", .{try root.greeting(&buf, "{{name}}")});
}

test {
    _ = root;
}
"##,
            ),
            (
                "src/root.zig",
                r##"const std = @import("std");

/// "Hello, <name>!" written into `buf`.
pub fn greeting(buf: []u8, name: []const u8) ![]u8 {
    return std.fmt.bufPrint(buf, "Hello, {s}!", .{name});
}

test "greets by name" {
    var buf: [128]u8 = undefined;
    try std.testing.expectEqualStrings("Hello, maze!", try greeting(&buf, "maze"));
}
"##,
            ),
        ],
        tests: &[],
        run: Some("zig build run"),
        test_run: Some("zig build test"),
        gitignore: ".zig-cache/\nzig-out/\n",
        main: "src/main.zig",
    },
    Starter {
        title: "Roblox Place (Rojo)",
        subtitle: "Luau · Rojo 7 · Roblox Studio",
        language: "Luau",
        build: "Rojo",
        default_name: "roblox-place",
        files: &[
            (
                "default.project.json",
                r##"{
  "name": "{{name}}",
  "tree": {
    "$className": "DataModel",
    "ReplicatedStorage": {
      "Shared": { "$path": "src/shared" }
    },
    "ServerScriptService": {
      "Server": { "$path": "src/server" }
    },
    "StarterPlayer": {
      "StarterPlayerScripts": {
        "Client": { "$path": "src/client" }
      }
    }
  }
}
"##,
            ),
            (
                "src/shared/Greeting.luau",
                "--!strict\nlocal Greeting = {}\n\n-- \"Hello, <name>!\"\nfunction Greeting.greet(name: string): string\n\treturn `Hello, {name}!`\nend\n\nreturn Greeting\n",
            ),
            (
                "src/server/init.server.luau",
                "local ReplicatedStorage = game:GetService(\"ReplicatedStorage\")\nlocal Greeting = require(ReplicatedStorage.Shared.Greeting)\n\nprint(Greeting.greet(\"{{name}}\"))\n",
            ),
            (
                "src/client/init.client.luau",
                "local Players = game:GetService(\"Players\")\nlocal ReplicatedStorage = game:GetService(\"ReplicatedStorage\")\nlocal Greeting = require(ReplicatedStorage.Shared.Greeting)\n\nprint(Greeting.greet(Players.LocalPlayer.Name))\n",
            ),
            (
                "README.md",
                "# {{name}}\n\nA Roblox place for [Rojo](https://rojo.space): run `rojo serve`, then\nconnect from the Rojo plugin in Roblox Studio. `rojo build -o {{kebab}}.rbxlx`\nwrites a place file.\n",
            ),
        ],
        tests: &[],
        run: Some("rojo serve"),
        test_run: None,
        gitignore: "*.rbxlx\n*.rbxl\nsourcemap.json\n",
        main: "src/shared/Greeting.luau",
    },
    Starter {
        title: "Haskell (Stack)",
        subtitle: "GHC · Stack · hspec",
        language: "Haskell",
        build: "Stack",
        default_name: "haskell-stack",
        files: &[
            ("stack.yaml", "resolver: lts-23.0\npackages:\n  - .\n"),
            (
                "package.yaml",
                "name: {{kebab}}\nversion: 0.1.0.0\n\ndependencies:\n  - base >= 4 && < 5\n\nlibrary:\n  source-dirs: src\n\nexecutables:\n  {{kebab}}:\n    main: Main.hs\n    source-dirs: app\n    dependencies:\n      - {{kebab}}\n\ntests:\n  {{kebab}}-test:\n    main: Spec.hs\n    source-dirs: test\n    dependencies:\n      - {{kebab}}\n      - hspec\n",
            ),
            (
                "src/Greeting.hs",
                "module Greeting (greeting) where\n\n-- | \"Hello, <name>!\"\ngreeting :: String -> String\ngreeting name = \"Hello, \" ++ name ++ \"!\"\n",
            ),
            (
                "app/Main.hs",
                "module Main (main) where\n\nimport Greeting (greeting)\n\nmain :: IO ()\nmain = putStrLn (greeting \"{{name}}\")\n",
            ),
            (
                "test/Spec.hs",
                "import Greeting (greeting)\nimport Test.Hspec\n\nmain :: IO ()\nmain = hspec $\n  describe \"greeting\" $\n    it \"greets by name\" $\n      greeting \"maze\" `shouldBe` \"Hello, maze!\"\n",
            ),
        ],
        tests: &[],
        run: Some("stack run"),
        test_run: Some("stack test"),
        gitignore: ".stack-work/\n*.cabal\n",
        main: "src/Greeting.hs",
    },
];
