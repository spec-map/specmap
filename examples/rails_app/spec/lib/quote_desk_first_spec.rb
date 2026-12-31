RSpec.describe "quote desk" do
  it "prices through an endless method in another file" do
    expect(QuoteDesk.quote(3)).to eq(30)
  end
end
