module ThreadedReport
  def self.total(numbers)
    numbers.map { |number| Thread.new { ThreadWork.double(number) } }.sum(&:value)
  end
end
