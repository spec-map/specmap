RSpec.describe DistanceFormatter do
  it "converts kilometres" do
    expect(described_class.metres(2, :km)).to eq(2000)
  end
end
