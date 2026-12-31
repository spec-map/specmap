RSpec.describe "PriceQuote, built by a second spec" do
  it "keeps its currency" do
    expect(PriceQuote.new(amount: 10, currency: "EUR").currency).to eq("EUR")
  end

  it "builds a range with brackets" do
    expect(ItemRange[2, 3].last_item).to eq(3)
  end
end
