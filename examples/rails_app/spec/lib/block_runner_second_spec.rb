RSpec.describe "block runner" do
  it "doubles through a block defined in another file" do
    expect(BlockRunner.double(4)).to eq(8)
  end
end
