RSpec.describe ReleaseGate do
  it "turns the new weekly digest on when its flag is enabled" do
    expect(described_class.weekly_digest_v2?([:weekly_digest_v2])).to be(true)
    expect(described_class.weekly_digest_v2?([])).to be(false)
  end
end
