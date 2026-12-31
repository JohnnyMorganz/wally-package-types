use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "wally-package-types-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, contents: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn setup(&self, project_dir: &str, sourcemap_path: &str) {
        self.write(
            "Packages/Pkg.lua",
            "return require(script.Parent._Index[\"test_pkg@1.0.0\"].pkg)\n",
        );
        self.write(
            "Packages/_Index/test_pkg@1.0.0/pkg/init.luau",
            "export type Test = string\nreturn {}\n",
        );
        self.write(
            &Path::new(project_dir)
                .join("test.project.json")
                .to_string_lossy(),
            "{}",
        );
        // Rojo emits paths relative to its project directory, not the output file.
        let prefix = if project_dir == "." { "" } else { "../" };
        let map = serde_json::json!({
            "name": "Demo",
            "className": "DataModel",
            "filePaths": ["test.project.json"],
            "children": [{
                "name": "Packages",
                "className": "Folder",
                "children": [{
                    "name": "Pkg",
                    "className": "ModuleScript",
                    "filePaths": [format!("{prefix}Packages/Pkg.lua")]
                }, {
                    "name": "_Index",
                    "className": "Folder",
                    "children": [{
                        "name": "test_pkg@1.0.0",
                        "className": "Folder",
                        "children": [{
                            "name": "pkg",
                            "className": "ModuleScript",
                            "filePaths": [format!("{prefix}Packages/_Index/test_pkg@1.0.0/pkg/init.luau")]
                        }]
                    }]
                }]
            }]
        });
        self.write(sourcemap_path, &map.to_string());
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_wally-package-types"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn assert_linked(&self, output: Output) {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(fs::read_to_string(self.0.join("Packages/Pkg.lua"))
            .unwrap()
            .contains("export type Test = REQUIRED_MODULE.Test"));
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn colocated_nested_project_and_sourcemap() {
    let fixture = Fixture::new();
    fixture.setup("mapping", "mapping/sourcemap.json");
    fixture.assert_linked(fixture.run(&["--sourcemap", "mapping/sourcemap.json", "Packages"]));
}

#[test]
fn sourcemap_output_elsewhere_retains_working_directory_resolution() {
    let fixture = Fixture::new();
    fixture.setup(".", "output/sourcemap.json");
    fixture.assert_linked(fixture.run(&["--sourcemap", "output/sourcemap.json", "Packages"]));
}

#[test]
fn explicit_project_directory_when_sourcemap_output_is_elsewhere() {
    let fixture = Fixture::new();
    fixture.setup("mapping", "output/sourcemap.json");
    fixture.assert_linked(fixture.run(&[
        "--sourcemap",
        "output/sourcemap.json",
        "--project-dir",
        "mapping",
        "Packages",
    ]));
}

#[test]
fn explicit_project_directory_takes_precedence_over_working_directory() {
    let fixture = Fixture::new();
    fixture.setup("mapping", "mapping/sourcemap.json");
    fixture.write("test.project.json", "{}");
    fixture.assert_linked(fixture.run(&[
        "--sourcemap",
        "mapping/sourcemap.json",
        "--project-dir",
        "mapping",
        "Packages",
    ]));
}

#[test]
fn absolute_sourcemap_path() {
    let fixture = Fixture::new();
    fixture.setup("mapping", "mapping/sourcemap.json");
    let sourcemap = fixture.0.join("mapping/sourcemap.json");
    fixture.assert_linked(fixture.run(&["--sourcemap", sourcemap.to_str().unwrap(), "Packages"]));
}
