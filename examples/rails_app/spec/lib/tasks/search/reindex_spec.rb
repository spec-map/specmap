require "./lib/tasks/search/reindex"

RSpec.describe Search::Reindex do
  it "rounds the last batch up" do
    expect(described_class.batches(1001, 500)).to eq(3)
  end
end
