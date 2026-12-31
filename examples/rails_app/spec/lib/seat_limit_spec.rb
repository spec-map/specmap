RSpec.describe SeatLimit do
  it "allows a team within the limit" do
    expect(described_class.check!(3)).to eq(3)
  end

  it "stops a team above the limit" do
    expect { described_class.check!(6) }.to raise_error(StandardError, "seats")
  end
end
