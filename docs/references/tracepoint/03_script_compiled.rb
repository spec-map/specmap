require "tmpdir"

Dir.mktmpdir do |folder|
  required = File.join(folder, "required_file.rb")
  loaded = File.join(folder, "loaded_file.rb")
  File.write(required, "1 + 1\n")
  File.write(loaded, "2 + 2\n")

  compiled = TracePoint.new(:script_compiled) do |trace|
    sequence = trace.instruction_sequence
    source = trace.eval_script ? "eval of #{trace.eval_script.inspect}" : "a file"
    puts "compiled #{File.basename(sequence.path)} (#{source})"
  end

  compiled.enable do
    require required
    require required
    load loaded
    load loaded
    eval("3 + 3")
    eval("4 + 4", binding, "a_label.rb", 1)
  end
end
