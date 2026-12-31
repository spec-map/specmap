RSpec.describe Exhibit do
  it "validates the primary color" do
    expect(build(:exhibit, primary_color: "red")).not_to be_valid
    expect(build(:exhibit, primary_color: "#ABCDEF")).to be_valid
  end

  it "can be published (Publishable concern)" do
    kit = create(:exhibit)
    expect { kit.publish! }.to change { described_class.published.count }.by(1)
  end
end
