require "benchmark"

def step(number) = number + 1

def run_loop
  total = 0
  2_000_000.times { total = step(total) }
  total
end

plain = Benchmark.realtime { run_loop }

seen = false
targeted = TracePoint.new(:call) { seen = true }
targeted.enable(target: method(:step))
with_target = Benchmark.realtime { run_loop }
targeted.disable

lines = 0
global = TracePoint.new(:line) { lines += 1 }
global.enable
with_lines = Benchmark.realtime { run_loop }
global.disable

puts format("no trace point:        %.2fs", plain)
puts format("targeted :call:        %.2fs (%.1fx)", with_target, with_target / plain)
puts format("global :line:          %.2fs (%.1fx), %d events", with_lines, with_lines / plain, lines)
puts "YJIT enabled: #{defined?(RubyVM::YJIT) && RubyVM::YJIT.enabled? ? 'yes' : 'no'}"
