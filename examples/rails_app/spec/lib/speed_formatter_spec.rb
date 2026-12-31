RSpec.describe SpeedFormatter do
  it "converts miles per hour" do
    expect(described_class.metres_per_hour(1, :mi)).to eq(1609)
  end
end
