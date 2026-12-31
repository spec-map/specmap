RSpec.describe "retry attempts" do
  it "takes a different path on the second attempt" do
    expect([0, 1].map { |attempt| RetryAttempts.run(attempt) }).to eq(%i[first second])
  end
end
