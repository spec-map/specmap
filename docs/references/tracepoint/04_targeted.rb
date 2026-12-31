class Greeter
  def hello = "hello"

  def goodbye = "goodbye"
end

calls = TracePoint.new(:call) { |trace| puts "called #{trace.method_id}" }
calls.enable(target: Greeter.instance_method(:hello))

greeter = Greeter.new
puts greeter.hello
puts greeter.goodbye
puts greeter.hello
