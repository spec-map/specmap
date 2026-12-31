RSpec.describe "release flags" do
  it "describes every flag" do
    ReleaseFlags::VALUES.each { |flag| expect(ReleaseFlags::DESCRIPTIONS).to have_key(flag) }
  end
end
