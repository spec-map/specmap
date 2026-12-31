RSpec.describe "threaded report" do
  it "adds up work done on other threads" do
    expect(ThreadedReport.total([1, 2, 3])).to eq(12)
  end
end
