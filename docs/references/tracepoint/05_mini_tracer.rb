require "tmpdir"

Dir.mktmpdir do |folder|
  project = File.realpath(folder)
  File.write(File.join(project, "price.rb"), "class Price\n  def self.of(cents) = cents / 100.0\nend\n")
  File.write(File.join(project, "label.rb"), "class Label\n  def self.for(name) = name.upcase\nend\n")
  File.write(File.join(project, "limits.rb"), "module Limits\n  MAXIMUM = 10\nend\n")

  seen = {}
  watchers = []

  compiled = TracePoint.new(:script_compiled) do |trace|
    sequence = trace.instruction_sequence
    path = sequence.absolute_path
    next unless path&.start_with?(project)

    name = File.basename(path)
    seen[name] = :loaded
    calls = TracePoint.new(:call, :b_call) { seen[name] = :called }
    begin
      calls.enable(target: sequence)
      watchers << calls
    rescue ArgumentError
      nil
    end
  end
  compiled.enable

  %w[price label limits].each { |file| require File.join(project, file) }
  puts "after loading: #{seen}"

  seen.clear
  Price.of(250)
  Limits::MAXIMUM
  puts "after one spec: #{seen}"

  seen.clear
  Label.for("draft")
  puts "after another spec: #{seen}"

  (watchers << compiled).each { |watcher| watcher.disable }
end
