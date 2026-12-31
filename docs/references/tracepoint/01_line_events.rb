def describe(number)
  kind = number.even? ? "even" : "odd"
  "#{number} is #{kind}"
end

lines = TracePoint.new(:line) do |trace|
  next unless trace.path == __FILE__

  puts "line #{trace.lineno} in #{trace.method_id || 'the top level'}"
end

lines.enable { puts describe(3) }
