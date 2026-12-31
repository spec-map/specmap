module SuiteReport
  def self.finish
    RSpec.world.example_count
  end
end
