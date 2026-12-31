RSpec.describe Partners::Archive do
  it "takes its display name from the base class" do
    expect(described_class.new.display_name).to eq("Archive")
  end
end
