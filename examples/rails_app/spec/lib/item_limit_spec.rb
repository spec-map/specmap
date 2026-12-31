RSpec.describe ItemLimit do
  it "allows a shelf within the limit" do
    expect(described_class.check!(10)).to eq(10)
  end

  it "stops a shelf above the limit" do
    expect { described_class.check!(101) }.to raise_error(StandardError, "rows")
  end
end
