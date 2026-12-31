module RetryAttempts
  def self.run(attempt) = attempt.zero? ? RetryFirstPath.run : RetrySecondPath.run
end
