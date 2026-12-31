mod support_e4;

use serde_json::json;
use std::fs;
use support_e4::{
    assert_contains_all, assert_contains_none, temp_root, trace_files, trace_script, write_file,
};

const READ_BINARY_PATH: &str = r#"
outside = File.join(Dir.tmpdir, "specmap-caf\xC3\xA9-#{Process.pid}".b)
File.binwrite(outside, "x")
inside = File.join(Dir.pwd, "data-caf\xC3\xA9.txt").b
File.binwrite(inside, "y")
print File.read(outside), File.read(inside)
"#;

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn hooks_in_a_project_whose_path_is_not_ascii_never_fail_the_code_they_hook() {
    let root = temp_root("specmap-café-");
    let traced = trace_script(
        root.path(),
        &format!("require \"tmpdir\"\n{READ_BINARY_PATH}"),
    );
    assert_eq!(traced.stderr, "");
    assert_eq!(traced.exit_code, 0);
    assert_eq!(traced.stdout, "xy");
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn hooks_in_a_project_whose_path_is_not_ascii_still_write_the_trace() {
    let root = temp_root("specmap-café-");
    let traced = trace_script(
        root.path(),
        &format!("require \"tmpdir\"\n{READ_BINARY_PATH}"),
    );
    assert_contains_all(&traced.payload["root"], &["data-café.txt"]);
}

const ODD_NAMES: [(&str, &str); 3] = [
    ("base.rb", "module Weird\n  class Base; end\nend\n"),
    (
        "named.rb",
        "class Weird::Named < Weird::Base\n  def self.name = :symbolic\nend\n",
    ),
    (
        "raising.rb",
        "class Weird::Raising < Weird::Base\n  def self.name = raise(\"no name\")\nend\n",
    ),
];

const ODD_NAMES_SCRIPT: &str = r#"require_relative "base"
require_relative "named"
require_relative "raising"
SpecmapTracer.end_boot!
SpecmapTracer.begin_group("spec/named_spec.rb")
Weird::Named.new
SpecmapTracer.end_group
SpecmapTracer.begin_group("spec/raising_spec.rb")
Weird::Raising.new
SpecmapTracer.end_group
"#;

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_class_that_overrides_its_name_with_a_symbol_still_credits_its_ancestors() {
    let root = temp_root("specmap-names-");
    let traced = trace_files(root.path(), &ODD_NAMES, ODD_NAMES_SCRIPT);
    assert_eq!(traced.stderr, "");
    assert_contains_all(
        &traced.payload["specs"]["spec/named_spec.rb"],
        &["base.rb", "named.rb"],
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_class_whose_name_raises_still_credits_its_ancestors() {
    let root = temp_root("specmap-names-");
    let traced = trace_files(root.path(), &ODD_NAMES, ODD_NAMES_SCRIPT);
    assert_contains_all(
        &traced.payload["specs"]["spec/raising_spec.rb"],
        &["base.rb", "raising.rb"],
    );
}

const RAISED: [(&str, &str); 2] = [
    ("base_error.rb", "class BaseError < StandardError; end\n"),
    ("plain_error.rb", "class PlainError < BaseError; end\n"),
];

const RAISED_SCRIPT: &str = r#"require_relative "base_error"
require_relative "plain_error"
SpecmapTracer.end_boot!
SpecmapTracer.begin_group("spec/class_spec.rb")
begin; raise PlainError; rescue PlainError; end
SpecmapTracer.end_group
SpecmapTracer.begin_group("spec/message_spec.rb")
begin; raise PlainError, "message"; rescue PlainError; end
SpecmapTracer.end_group
SpecmapTracer.begin_group("spec/quiet_spec.rb")
SpecmapTracer.end_group
"#;

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn an_error_class_raised_by_name_credits_its_file_and_ancestors() {
    let root = temp_root("specmap-raise-");
    let traced = trace_files(root.path(), &RAISED, RAISED_SCRIPT);
    assert_eq!(traced.stderr, "");
    assert_eq!(
        traced.payload["specs"]["spec/class_spec.rb"],
        json!(["base_error.rb", "plain_error.rb"])
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn an_error_class_raised_with_a_message_credits_its_file_and_ancestors() {
    let root = temp_root("specmap-raise-");
    let traced = trace_files(root.path(), &RAISED, RAISED_SCRIPT);
    assert_eq!(
        traced.payload["specs"]["spec/message_spec.rb"],
        json!(["base_error.rb", "plain_error.rb"])
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_spec_that_raises_nothing_is_credited_with_nothing() {
    let root = temp_root("specmap-raise-");
    let traced = trace_files(root.path(), &RAISED, RAISED_SCRIPT);
    assert_eq!(traced.payload["specs"]["spec/quiet_spec.rb"], json!([]));
}

const VALUE_OBJECTS: [(&str, &str, &str, &str); 5] = [
    (
        "point.rb",
        "Point = Data.define(:x, :y)\n",
        "Point.new(x: 1, y: 2)",
        "Point[1, 2]",
    ),
    (
        "pair.rb",
        "Pair = Struct.new(:left, :right)\n",
        "Pair.new(1, 2)",
        "Pair[1, 2]",
    ),
    (
        "options.rb",
        "Options = Struct.new(:verbose, keyword_init: true)\n",
        "Options.new(verbose: true)",
        "Options[verbose: true]",
    ),
    (
        "named_pair.rb",
        "class NamedPair < Struct.new(:left, :right); end\n",
        "NamedPair.new(1, 2)",
        "NamedPair[1, 2]",
    ),
    (
        "tagged_point.rb",
        "class TaggedPoint < Data.define(:tag); end\n",
        "TaggedPoint.new(tag: \"a\")",
        "TaggedPoint[\"a\"]",
    ),
];

fn value_object_trace(brackets: bool) -> support_e4::Traced {
    let root = temp_root("specmap-values-");
    let mut script: Vec<String> = VALUE_OBJECTS
        .iter()
        .map(|(file, ..)| format!("require_relative {file:?}"))
        .collect();
    script.push("SpecmapTracer.end_boot!".to_string());
    for (file, _, new_call, bracket_call) in VALUE_OBJECTS {
        let call = if brackets { bracket_call } else { new_call };
        script.push(format!("SpecmapTracer.begin_group(\"spec/{file}\")"));
        script.push(format!("print {call}.class"));
        script.push("SpecmapTracer.end_group".to_string());
    }
    for (file, source, ..) in VALUE_OBJECTS {
        write_file(root.path(), file, source);
    }
    let traced = trace_script(root.path(), &format!("{}\n", script.join("\n")));
    drop(root);
    traced
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_struct_or_data_class_credits_its_file_to_a_spec_that_builds_one_with_new() {
    let traced = value_object_trace(false);
    assert_eq!(traced.stderr, "");
    assert_eq!(traced.stdout, "PointPairOptionsNamedPairTaggedPoint");
    let expected: serde_json::Value = serde_json::from_str(
        r#"{"spec/point.rb":["point.rb"],"spec/pair.rb":["pair.rb"],"spec/options.rb":["options.rb"],"spec/named_pair.rb":["named_pair.rb"],"spec/tagged_point.rb":["tagged_point.rb"]}"#,
    )
    .unwrap();
    assert_eq!(traced.payload["specs"], expected);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_struct_or_data_class_credits_its_file_to_a_spec_that_builds_one_with_brackets() {
    let traced = value_object_trace(true);
    assert_eq!(traced.stderr, "");
    let expected: serde_json::Value = serde_json::from_str(
        r#"{"spec/point.rb":["point.rb"],"spec/pair.rb":["pair.rb"],"spec/options.rb":["options.rb"],"spec/named_pair.rb":["named_pair.rb"],"spec/tagged_point.rb":["tagged_point.rb"]}"#,
    )
    .unwrap();
    assert_eq!(traced.payload["specs"], expected);
}

const NAMED_SCRIPT: &str = r#"autoload :Lazy, File.expand_path("lazy.rb", __dir__)
require_relative "settings"
SpecmapTracer.end_boot!
SpecmapTracer.begin_group("spec/loader_spec.rb")
require_relative "limits"
require_relative "base_job"
require_relative "report_job"
SpecmapTracer.end_group
SpecmapTracer.begin_group("spec/named_spec.rb")
SpecmapTracer.end_group
SpecmapTracer.begin_group("spec/silent_spec.rb")
SpecmapTracer.end_group
SpecmapTracer.begin_group("spec/missing_spec.rb")
SpecmapTracer.end_group
"#;

const NAMED_SPEC: &str = "# TODO: Lazy::LIMIT is mentioned here and never used\nLimits::MAXIMUM\nSettings::REGION\nexpect(ReportJob).to have_enqueued(\"Missing::Constant\", :Symbol)\n";

fn named_trace() -> support_e4::Traced {
    let root = temp_root("specmap-named-");
    fs::create_dir(root.path().join("spec")).unwrap();
    let traced = trace_files(
        root.path(),
        &[
            ("limits.rb", "module Limits\n  MAXIMUM = 3\nend\n"),
            ("report_job.rb", "class ReportJob < BaseJob\nend\n"),
            ("base_job.rb", "class BaseJob\nend\n"),
            (
                "lazy.rb",
                "print \"lazy loaded\"\nmodule Lazy\n  LIMIT = 1\nend\n",
            ),
            ("settings.rb", "module Settings\n  REGION = \"eu\"\nend\n"),
            ("spec/named_spec.rb", NAMED_SPEC),
            ("spec/silent_spec.rb", "String.new\n"),
        ],
        NAMED_SCRIPT,
    );
    drop(root);
    traced
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_constant_a_spec_file_names_credits_its_file_with_ancestors_and_skips_boot_definitions() {
    let traced = named_trace();
    assert_eq!(traced.stderr, "");
    assert_eq!(
        traced.payload["specs"]["spec/named_spec.rb"],
        json!(["base_job.rb", "limits.rb", "report_job.rb"])
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_constant_a_spec_file_names_loads_nothing() {
    let traced = named_trace();
    assert_eq!(traced.stdout, "");
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_spec_file_naming_no_project_constant_is_credited_with_nothing() {
    let traced = named_trace();
    assert_eq!(traced.payload["specs"]["spec/silent_spec.rb"], json!([]));
    assert_eq!(traced.payload["specs"]["spec/missing_spec.rb"], json!([]));
}

const REQUIRED_TWICE_SCRIPT: &str = r#"$LOAD_PATH.unshift(File.expand_path("lib", __dir__))
SpecmapTracer.end_boot!
SpecmapTracer.begin_group("spec/first_spec.rb")
require "first_user"
SpecmapTracer.end_group
SpecmapTracer.begin_group("spec/second_spec.rb")
require "second_user"
require "json"
SpecmapTracer.end_group
"#;

fn required_twice_trace() -> support_e4::Traced {
    let root = temp_root("specmap-required-");
    let traced = trace_files(
        root.path(),
        &[
            ("lib/table.rb", "TABLE = { a: 1 }.freeze\n"),
            (
                "lib/first_user.rb",
                "require \"table\"\nFIRST = TABLE[:a]\n",
            ),
            (
                "lib/second_user.rb",
                "require \"table\"\nSECOND = TABLE[:a]\n",
            ),
        ],
        REQUIRED_TWICE_SCRIPT,
    );
    drop(root);
    traced
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_require_of_an_already_loaded_file_records_an_indirect_dependency_for_the_first_requirer() {
    let traced = required_twice_trace();
    assert_eq!(traced.stderr, "");
    assert_eq!(
        traced.payload["indirect_dependencies"]["lib/first_user.rb"],
        json!(["lib/table.rb"])
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_require_of_an_already_loaded_file_records_an_indirect_dependency_for_the_second_requirer() {
    let traced = required_twice_trace();
    assert_eq!(
        traced.payload["indirect_dependencies"]["lib/second_user.rb"],
        json!(["lib/table.rb"])
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_require_of_an_already_loaded_file_credits_the_second_spec_with_its_requirer() {
    let traced = required_twice_trace();
    assert_eq!(
        traced.payload["specs"]["spec/second_spec.rb"],
        json!(["lib/second_user.rb"])
    );
}

const SUITE_LOADS_SCRIPT: &str = r#"require_relative "boot"
SpecmapTracer.end_boot!
SpecmapTracer.begin_load("spec/owner_spec.rb")
require_relative "owned"
SpecmapTracer.end_load
require_relative "loaded_late"
require_relative "used_late"
UsedLate.value
File.read("read_late.txt")
SpecmapTracer.begin_group("spec/owner_spec.rb")
LoadedLate.value
SpecmapTracer.end_group
"#;

fn suite_loads_trace() -> support_e4::Traced {
    let root = temp_root("specmap-suite-");
    let traced = trace_files(
        root.path(),
        &[
            ("boot.rb", "BOOT = 1\n"),
            ("owned.rb", "OWNED = 1\n"),
            (
                "loaded_late.rb",
                "module LoadedLate\n  def self.value = 1\nend\n",
            ),
            (
                "used_late.rb",
                "module UsedLate\n  def self.value = 2\nend\n",
            ),
            ("read_late.txt", "data\n"),
        ],
        SUITE_LOADS_SCRIPT,
    );
    drop(root);
    traced
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn files_code_outside_any_spec_loads_after_the_spec_files_are_boot_files() {
    let traced = suite_loads_trace();
    assert_eq!(traced.stderr, "");
    assert_contains_all(
        &traced.payload["root"],
        &["boot.rb", "loaded_late.rb", "read_late.txt", "used_late.rb"],
    );
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn a_file_only_a_spec_file_loads_is_not_a_boot_file() {
    let traced = suite_loads_trace();
    assert_contains_none(&traced.payload["root"], &["owned.rb"]);
    assert_eq!(traced.payload["loaded_by_specs"], json!(["owned.rb"]));
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn files_loaded_after_the_spec_files_are_listed_apart_when_nothing_outside_a_spec_ran_them() {
    let traced = suite_loads_trace();
    assert_eq!(
        traced.payload["loaded_outside_specs"],
        json!(["loaded_late.rb"])
    );
    assert_eq!(
        traced.payload["specs"]["spec/owner_spec.rb"],
        json!(["loaded_late.rb", "owned.rb"])
    );
}

const READERS: [(&str, &str); 13] = [
    ("read-string.yml", "File.read(path.to_s)"),
    ("read-pathname.yml", "File.read(path)"),
    ("readlines.yml", "File.readlines(path)"),
    ("foreach.yml", "File.foreach(path) { }"),
    ("binread.yml", "File.binread(path)"),
    ("io-read.yml", "IO.read(path)"),
    ("open.yml", "File.open(path) { }"),
    ("new-string.yml", "File.new(path.to_s).close"),
    ("new-pathname.yml", "File.new(path).close"),
    ("kernel-open.yml", "open(path.to_s) { |f| f.read }"),
    (
        "kernel-dot-open.yml",
        "Kernel.open(path.to_s) { |f| f.read }",
    ),
    ("copy-stream.yml", "IO.copy_stream(path.to_s, IO::NULL)"),
    ("pathname-read.yml", "path.read"),
];

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn hooks_record_the_file_whichever_standard_api_reads_it() {
    let root = temp_root("specmap-readers-");
    let mut lines = vec![
        "require \"pathname\"".to_string(),
        "base = Pathname.new(Dir.pwd)".to_string(),
    ];
    for (file, read) in READERS {
        write_file(root.path(), file, "x: 1\n");
        lines.push(format!("path = base.join({file:?})"));
        lines.push(read.to_string());
    }
    let traced = trace_script(root.path(), &format!("{}\n", lines.join("\n")));
    assert_eq!(traced.stderr, "");
    assert_eq!(traced.exit_code, 0);
    let files: Vec<&str> = READERS.iter().map(|(file, _)| *file).collect();
    assert_contains_all(&traced.payload["root"], &files);
}

const CHECKS: [(&str, &str); 12] = [
    ("exist-string.yml", "File.exist?(path.to_s)"),
    ("exist-pathname.yml", "File.exist?(path)"),
    ("file.yml", "File.file?(path)"),
    ("readable.yml", "File.readable?(path)"),
    ("size.yml", "File.size?(path)"),
    ("zero.yml", "File.zero?(path)"),
    ("filetest.yml", "FileTest.exist?(path)"),
    ("pathname-exist.yml", "path.exist?"),
    ("pathname-file.yml", "path.file?"),
    ("directory", "File.directory?(path)"),
    ("dir-exist", "Dir.exist?(path)"),
    ("pathname-directory", "path.directory?"),
];

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn hooks_record_a_path_project_code_checked_for_and_did_not_find() {
    let root = temp_root("specmap-checks-");
    let mut lines = vec![
        "require \"pathname\"".to_string(),
        "base = Pathname.new(Dir.pwd)".to_string(),
        "found = []".to_string(),
    ];
    for (file, check) in CHECKS {
        lines.push(format!("path = base.join({file:?})"));
        lines.push(format!("found << ({check} ? 1 : 0)"));
    }
    lines.push("print found.sum".to_string());
    let traced = trace_script(root.path(), &format!("{}\n", lines.join("\n")));
    assert_eq!(traced.stderr, "");
    assert_eq!(traced.exit_code, 0);
    assert_eq!(traced.stdout, "0");
    let files: Vec<&str> = CHECKS.iter().map(|(file, _)| *file).collect();
    assert_contains_all(&traced.payload["root"], &files);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn hooks_record_a_file_project_code_checked_for_and_found_without_reading_it() {
    let root = temp_root("specmap-checks-");
    write_file(root.path(), "switch.on", "");
    let traced = trace_script(root.path(), "print File.exist?(\"switch.on\")\n");
    assert_eq!(traced.stdout, "true");
    assert_contains_all(&traced.payload["root"], &["switch.on"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn hooks_leave_out_a_path_only_code_outside_the_project_checked_for() {
    let root = temp_root("specmap-checks-");
    let outside = temp_root("specmap-gem-");
    write_file(
        outside.path(),
        "static.rb",
        "module Static\n  def self.serve(path) = File.exist?(path)\nend\n",
    );
    let script = format!(
        "require {:?}\nprint Static.serve(File.join(Dir.pwd, \"public/shelves/612.html\"))\n",
        outside.path().join("static.rb")
    );
    let traced = trace_script(root.path(), &script);
    assert_eq!(traced.stdout, "false");
    assert_contains_none(&traced.payload["root"], &["public/shelves/612.html"]);
}

const WRITES_AND_READS: &str = r#"File.write("input.txt", "in")
File.write("both.txt", "in")
File.write("updated.txt", "in")
File.open("written.txt", "w") { |file| file.write("out") }
File.open("binary.txt", "wb") { |file| file.write("out") }
File.new("appended.txt", "a").close
File.open("flags.txt", File::WRONLY | File::CREAT) { |file| file.write("out") }
File.open("keyword.txt", mode: "w") { |file| file.write("out") }
File.open("input.txt") { |file| file.read }
File.open("both.txt", "w+") { |file| file.write("out") }
File.open("updated.txt", File::RDWR) { |file| file.read }
"#;

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn files_opened_only_for_writing_are_not_recorded_while_files_opened_for_both_are() {
    let root = temp_root("specmap-writes-");
    let traced = trace_script(root.path(), WRITES_AND_READS);
    assert_eq!(traced.stderr, "");
    assert_eq!(traced.exit_code, 0);
    let data: Vec<String> = support_e4::strings(&traced.payload["root"])
        .into_iter()
        .filter(|file| file.ends_with(".txt"))
        .collect();
    assert_eq!(data, ["both.txt", "input.txt", "updated.txt"]);
}

const CREATED_THEN_READ: &str = r#"require "fileutils"
require "pathname"
require "tmpdir"
outside = File.join(Dir.tmpdir, "specmap-created-#{Process.pid}.txt")
File.write("write.out", "x")
File.binwrite("binwrite.out", "x")
IO.write("io-write.out", "x")
File.open("open-w.out", "w") { |file| file.write("x") }
File.open("open-w-plus.out", "w+") { |file| file.write("x") }
File.open("open-a.out", "a") { |file| file.write("x") }
File.open("open-keyword.out", mode: "wb") { |file| file.write("x") }
File.open("open-flags.out", File::RDWR | File::CREAT) { |file| file.write("x") }
File.new("new-w.out", "w").close
IO.copy_stream("kept.txt", "copy-stream.out")
Pathname.new("pathname.out").write("x")
FileUtils.cp("kept.txt", "cp.out")
File.write(outside, "x")
File.rename(outside, "renamed-in.out")
File.write("moved-from.out", "x")
FileUtils.mv("moved-from.out", "moved-to.out")
File.write("checked-first.out", "x") unless File.exist?("checked-first.out")
File.write("overwritten.txt", "new")
File.delete("recreated.txt")
File.write("recreated.txt", "new")
File.rename("kept.txt", "renamed-kept.txt")
Dir["*.out", "*.txt"].each { |file| File.read(file) }
"#;

fn created_trace() -> (support_e4::Traced, Vec<String>) {
    let root = temp_root("specmap-created-");
    for file in ["kept.txt", "overwritten.txt", "recreated.txt"] {
        write_file(root.path(), file, "old");
    }
    let traced = trace_script(root.path(), CREATED_THEN_READ);
    let mut outputs: Vec<String> = fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".out"))
        .collect();
    outputs.sort();
    (traced, outputs)
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn files_the_process_created_are_listed_as_created() {
    let (traced, outputs) = created_trace();
    assert_eq!(traced.stderr, "");
    assert_eq!(traced.exit_code, 0);
    assert_eq!(outputs.len(), 15);
    let mut expected = outputs;
    expected.push("moved-from.out".to_string());
    expected.sort();
    assert_eq!(support_e4::strings(&traced.payload["created"]), expected);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn files_that_were_already_there_are_not_listed_as_created() {
    let (traced, _) = created_trace();
    assert_contains_all(
        &traced.payload["root"],
        &["overwritten.txt", "recreated.txt", "renamed-kept.txt"],
    );
    assert_contains_none(
        &traced.payload["created"],
        &[
            "overwritten.txt",
            "recreated.txt",
            "kept.txt",
            "renamed-kept.txt",
        ],
    );
}

const SOCKET_OPENS: &str = r#"require "socket"
UDPSocket.open { |socket| print socket.class }
UDPSocket.open.close
UDPSocket.new.close
Socket.open(:INET, :STREAM).close
TCPServer.open("127.0.0.1", 0).close
server = TCPServer.new("localhost", 0)
TCPSocket.open("localhost", server.addr[1]).close
TCPSocket.new("localhost", server.addr[1]).close
server.close
print File.open("data.txt") { |file| file.read }
print IO.open(IO.sysopen("other.txt")) { |io| io.read }
"#;

fn socket_trace() -> support_e4::Traced {
    let root = temp_root("specmap-sockets-");
    write_file(root.path(), "data.txt", "d");
    write_file(root.path(), "other.txt", "o");
    let traced = trace_script(root.path(), SOCKET_OPENS);
    drop(root);
    traced
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn the_open_hook_on_io_subclasses_passes_a_call_with_no_arguments_through() {
    let traced = socket_trace();
    assert_eq!(traced.stderr, "");
    assert_eq!(traced.exit_code, 0);
    assert_eq!(traced.stdout, "UDPSocketdo");
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn the_open_hook_on_io_subclasses_records_no_host_name_and_still_records_files() {
    let traced = socket_trace();
    assert_contains_all(&traced.payload["root"], &["data.txt"]);
    assert_contains_none(&traced.payload["root"], &["127.0.0.1", "localhost"]);
}

#[test]
#[ignore = "needs Docker, Ruby and Postgres"]
fn the_open_hook_keeps_the_error_ruby_raises_for_an_open_that_needs_an_argument() {
    let root = temp_root("specmap-sockets-");
    let traced = trace_script(
        root.path(),
        "begin\n  File.open\nrescue ArgumentError => error\n  print error.message\nend\n",
    );
    assert_eq!(traced.exit_code, 0);
    assert_eq!(
        traced.stdout,
        "wrong number of arguments (given 0, expected 1..3)"
    );
}
