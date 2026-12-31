module Limits
  MAXIMUM = 10
end

class Base
  def self.render = "rendered by #{name}"
end

class Card < Base
end

def heavy_work = 21 * 2

events = []
calls = TracePoint.new(:call) do |trace|
  events << "#{trace.method_id}, defined in #{trace.defined_class.inspect}" if trace.path == __FILE__
end

report = lambda do |title, &work|
  events.clear
  calls.enable(&work)
  puts "#{title}: #{events.empty? ? 'no event' : events.join('; ')}"
end

report.call("calling a method") { heavy_work }
report.call("reading a constant") { Limits::MAXIMUM }
report.call("calling Card.render") { Card.render }

Warning[:experimental] = false
events.clear
calls.enable
Ractor.new { heavy_work }.value
calls.disable
puts "calling the same method inside a Ractor: #{events.empty? ? 'no event' : events.join('; ')}"
