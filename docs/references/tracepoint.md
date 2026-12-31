# TracePoint

The tracer's native extension, `ext/specmap_native/specmap_native.c` in the `specmap-ruby` repository, is built on the VM events that Ruby's `TracePoint` exposes. It uses the C form of the same events (`rb_add_event_hook2` and `rb_tracepoint_new`) so that no Ruby block runs on each one. This page explains the events through `TracePoint`, which is the Ruby face of them and the easiest way to experiment: what they are, which ones there are, how the extension uses them, and what they cannot see. It comes with seven scripts to run and change. The scripts use `TracePoint`, not the extension.

[How the CLI traces Ruby from Rust](how_it_works.md) explains how the tracer gets into the test process. [Architecture](architecture.md) lists what the tracer does with each event.

## What TracePoint is

`TracePoint` is a hook into the Ruby VM. You name the events you care about and give a block, and the VM calls the block each time one of those events happens.

```ruby
calls = TracePoint.new(:call) { |trace| puts trace.method_id }
calls.enable
calls.disable
calls.enable { some_work }
```

- `TracePoint.new(*events) { |trace| ... }` builds a trace point. It does nothing yet.
- `enable` turns it on for the whole process, and `disable` turns it off.
- `enable` with a block turns it on for the duration of the block only, and only for the thread that called it.

The block receives the trace point, which answers questions about the event:

| Method | What it returns | Available for |
|---|---|---|
| `event` | The event name, such as `:call` | Every event |
| `path`, `lineno` | The file and line where it happened | Every event |
| `method_id` | The method's name | Call and return events |
| `defined_class` | The class or module that defines the method | Call and return events |
| `self` | The object the code is running on | Every event |
| `return_value` | What the method or block returned | Return events |
| `raised_exception` | The exception | `:raise` |
| `instruction_sequence` | The compiled code | `:script_compiled` |
| `eval_script` | The source string, for code compiled by `eval` | `:script_compiled` |

Asking for something an event does not have raises an error, for example `return_value` in a `:call` event.

## The events

| Event | Fires when | Used by the tracer |
|---|---|---|
| `:line` | A new line of Ruby code is about to run | |
| `:call`, `:return` | A method written in Ruby is entered or left | `:call` |
| `:c_call`, `:c_return` | A method written in C is entered or left (`Array#sum`) | |
| `:b_call`, `:b_return` | A block is entered or left | `:b_call` |
| `:class`, `:end` | A `class` or `module` body starts or ends | |
| `:raise` | An exception is raised | `:raise` |
| `:script_compiled` | Ruby compiles source: a `require`, a `load` or an `eval` | `:script_compiled` |
| `:thread_begin`, `:thread_end` | A thread starts or finishes | |

What each of the tracer's four events tells it:

- **`:script_compiled`**: a file was just loaded. This is the moment the tracer learns the file exists and gets hold of its compiled code.
- **`:call`**: a method in a project file ran, so the running spec uses that file.
- **`:b_call`**: a block in a project file ran. This covers code with no method call of its own, such as a callback or a `scope` lambda.
- **`:raise`**: an exception was raised, so the running spec uses the file of the exception's class. `raise Klass` builds the exception in C, which fires no `:call`.

## Targeted tracing

A trace point enabled with no argument is global: the VM calls its block for every matching event in the process, in gems and in Rails too. A trace point can also be limited to one piece of code:

```ruby
calls.enable(target: SomeClass.instance_method(:name))
calls.enable(target: instruction_sequence)
```

A targeted trace point fires only for events inside that method or that compiled code. The VM does no work for code outside the target, which makes it far cheaper than a global trace point that filters in its block.

An instruction sequence (`RubyVM::InstructionSequence`) is what Ruby compiles source code into before running it. Each file that is loaded becomes one, with nested ones for its methods and blocks. Targeting a file's instruction sequence covers everything defined in that file.

The first version of the tracer combined the two: one global `:script_compiled` trace point, and for each file under the project root a `:call` and `:b_call` trace point targeted at that file's instruction sequence. Script 5 below is that technique in about 20 lines.

`specmap_native.c` keeps the technique and moves it into C:

1. A global compiled-file hook (`rb_tracepoint_new` on `RUBY_EVENT_SCRIPT_COMPILED`) filters each file by the project root and the ignored prefixes, records it as loaded, and enables a call and block-call trace point targeted at that file's instruction sequence, through `TracePoint#enable(target:)`.
2. The targeted trace point has a C callback instead of a Ruby block. It writes one entry into a Ruby hash and, the first time a file or class is seen in a phase, calls `note_call` or `note_class` in Ruby.
3. A global raise hook credits the exception's class.

A global hook on `RUBY_EVENT_CALL` was tried first. It fires for every method of every gem, and it was no faster than the Ruby version. The targeted form is the one kept. The extension is built on first use. See "Native extension build" in [Features](features.md).

## What TracePoint does not see

| Blind spot | Why | What covers it |
|---|---|---|
| Reading a constant | It runs no method and no block, so no event fires | A constant a spec file names is credited by a scan of the spec's source. Otherwise see "Constants-only files" in [Known gaps](known_gaps.md) |
| A class with no method of its own | There is nothing in its file to call. `Card.render` runs code in the base class's file | The tracer also credits the receiver's class and ancestors. See "Declaration-only classes" in [Known gaps](known_gaps.md) |
| Code compiled before the hooks started | The compiled-file event already fired, so the file is never recorded as loaded and its calls are never hooked | At the end of boot, every project file in `$LOADED_FEATURES` becomes a boot file |
| Code inside a Ractor | Event hooks belong to one Ractor | Starting a Ractor credits every file loaded so far. See "Files first loaded inside a Ractor" in [Known gaps](known_gaps.md) |
| Methods written in C | They fire `:c_call`, which is far too frequent to leave on | Hooks on the specific methods that matter, such as `File.read` and `Class#new` |
| Data files | Reading a YAML file is not Ruby code running | Hooks on `File` and `IO`, Rails render notifications and I18n lookups |

## Cost

- **What the hook does on each event dominates.** The VM's part is small. A Ruby block costs an interpreter re-entry on every event, and a C hook does not. The native callback's work on an event is a hash write and an epoch comparison.
- **Fewer events is the main saving.** A global `:line` trace point fires for every line of every gem. The tracer listens to `:call` and `:b_call` only, which fire once per method or block.
- **YJIT.** Enabling a trace point on each instruction sequence costs more with the JIT on.

The measurements, including the comparison with Ruby's `Coverage`, are in [Architecture](architecture.md), under "Why the tracer does not use Coverage". Script 7 below shows the difference in kind on a small loop.

## Scripts to play with

The scripts are in [`tracepoint/`](tracepoint/). Each runs with `ruby <script>` on Ruby 4.0.10 and needs no gems. The outputs below are from those runs.

### 1. Line events

[`01_line_events.rb`](tracepoint/01_line_events.rb) enables a global `:line` trace point around one method call and prints each line of the script that runs.

```
line 12 in the top level
line 2 in describe
line 3 in describe
3 is odd
```

Try: add a second method that `describe` calls, and watch its lines appear between line 2 and line 3. `puts` itself adds nothing: it is written in C, and `:line` fires only for Ruby code.

### 2. Calls and returns

[`02_calls_and_returns.rb`](tracepoint/02_calls_and_returns.rb) prints `:call` and `:return` as an indented tree, with the class that defines each method and the value it returned.

```
-> Invoice#initialize
<- initialize returned [10, 20]
-> Invoice#total
  -> Invoice#subtotal
  <- subtotal returned 30
  -> Invoice#tax
    -> Invoice#subtotal
    <- subtotal returned 30
  <- tax returned 6
<- total returned 36
```

Try: add `:c_call` to the events and print `trace.method_id` for it. `Array#sum`, `Integer#*` and `Float#round` appear.

### 3. Script compiled

[`03_script_compiled.rb`](tracepoint/03_script_compiled.rb) shows when `:script_compiled` fires and what `instruction_sequence.path` holds.

```
compiled required_file.rb (a file)
compiled loaded_file.rb (a file)
compiled loaded_file.rb (a file)
compiled (eval at 03_script_compiled.rb:20) (eval of "3 + 3")
compiled a_label.rb (eval of "4 + 4")
```

- The file is required twice and compiled once: the second `require` does nothing.
- `load` compiles the file every time.
- `eval` with no path gets a made-up label. `eval` with a path reports that path, which is how the tracer sees code that a template compiler evaluates with a project file's name.

Try: replace one `eval` with `RubyVM::InstructionSequence.compile("5 + 5").eval`. No event fires, which is why the tracer wraps that method.

### 4. Targeted

[`04_targeted.rb`](tracepoint/04_targeted.rb) targets one method. The trace point stays silent for the other one.

```
called hello
hello
goodbye
called hello
hello
```

Try: change the target to `Greeter.instance_method(:goodbye)`, or drop `target:` to make it global.

### 5. A mini tracer

[`05_mini_tracer.rb`](tracepoint/05_mini_tracer.rb) is the technique of the tracer's first version, which used targeted trace points, in about 20 lines. It writes three small files to a temporary folder that stands in for a project, watches files as they compile, targets their instruction sequences, and prints which files ran in each phase.

```
after loading: {"price.rb" => :loaded, "label.rb" => :loaded, "limits.rb" => :loaded}
after one spec: {"price.rb" => :called}
after another spec: {"label.rb" => :called}
```

- All three files are seen when they load.
- The first "spec" calls `Price.of` and reads `Limits::MAXIMUM`. Only `price.rb` is credited: reading the constant fired nothing.
- `limits.rb` has no method or block, so `enable(target:)` raises `ArgumentError` for it. The script rescues that, as the tracer does: such a file can never produce a later call.

Try: add a method to `limits.rb` and call it in the first "spec". The file is then credited.

### 6. Blind spots

[`06_blind_spots.rb`](tracepoint/06_blind_spots.rb) runs four pieces of code under a `:call` trace point and prints what reached it.

```
calling a method: heavy_work, defined in Object
reading a constant: no event
calling Card.render: render, defined in #<Class:Base>
calling the same method inside a Ractor: no event
```

- The constant read fires nothing.
- `Card.render` fires an event for `Base`, where the method is defined. Nothing points at `Card`.
- The same `heavy_work` that was seen on the first line is invisible inside a Ractor.

Try: replace `Ractor.new { heavy_work }.value` with `Thread.new { heavy_work }.join`. The call is seen again: a trace point enabled without a block covers every thread.

### 7. Cost

[`07_cost.rb`](tracepoint/07_cost.rb) times the same loop of two million method calls three ways.

```
no trace point:        0.05s
targeted :call:        0.11s (2.3x)
global :line:          0.27s (5.5x), 6000014 events
YJIT enabled: no
```

The numbers change from machine to machine and run to run. The shape is what matters: the global `:line` trace point handled six million events, three for each call. The loop is the worst case for the targeted one too, since it does nothing except call the traced method. A real spec spends most of its time in gems, the database and Rails, none of which is traced.

Try: run it with `ruby --yjit 07_cost.rb`. The untraced loop gets faster and the traced ones do not, so both ratios go up.
