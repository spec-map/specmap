RSpec.describe "context seed" do
  before(:all) do
    @seed = ContextSeed.build
  end

  it "uses what the before(:context) hook built" do
    expect(@seed).to eq(2)
  end
end
