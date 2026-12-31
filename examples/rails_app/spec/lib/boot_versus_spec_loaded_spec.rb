RSpec.describe "boot and spec loaded files" do
  it "adds a constant loaded at boot to one first loaded here" do
    expect(BootLoadedRate::VALUE + SpecLoadedRate::VALUE).to eq(16)
  end
end
