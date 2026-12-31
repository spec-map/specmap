class Invoice
  def initialize(amounts) = @amounts = amounts

  def total = subtotal + tax

  def subtotal = @amounts.sum

  def tax = (subtotal * 0.2).round
end

depth = 0
calls = TracePoint.new(:call, :return) do |trace|
  if trace.event == :call
    puts "#{'  ' * depth}-> #{trace.defined_class}##{trace.method_id}"
    depth += 1
  else
    depth -= 1
    puts "#{'  ' * depth}<- #{trace.method_id} returned #{trace.return_value.inspect}"
  end
end

calls.enable { Invoice.new([10, 20]).total }
