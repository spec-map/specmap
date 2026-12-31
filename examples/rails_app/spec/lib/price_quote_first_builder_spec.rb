RSpec.describe "PriceQuote, built by a first spec" do
  it "keeps its amount" do
    expect(PriceQuote.new(amount: 10, currency: "USD").amount).to eq(10)
  end

  it "counts the rows of a range" do
    expect(ItemRange.new(1, 4).to_a).to eq([1, 4])
  end
end
