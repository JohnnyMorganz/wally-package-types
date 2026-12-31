# Wally Package Types Fixer

A small tool which fixes the issue of [wally](https://github.com/UpliftGames/wally) thunks not including exported types, necessary for proper Luau type checking support.

The tool takes in a path to a Packages folder, as well as a path to a generated sourcemap, and attempts to retrieve the relevant types and append them to the top of the package thunk

Install your wally packages

```sh
wally install
```

Generate a sourcemap (Rojo 7.1.0+) using

```sh
rojo sourcemap default.project.json --output sourcemap.json
```

then run

```sh
wally-package-types --sourcemap sourcemap.json Packages/
```

Rojo's sourcemap paths are relative to the directory of the project file.
If the project file and sourcemap are in a subdirectory, the tool can resolve
paths there when the project file is not found in the working directory.

If you write the sourcemap elsewhere, or need to disambiguate two project
files with the same name, supply the project directory explicitly:

```sh
rojo sourcemap source-mapping/test.project.json --output sourcemap.json
wally-package-types --sourcemap sourcemap.json --project-dir source-mapping Packages/
```

The package folder arguments remain relative to your working directory.
