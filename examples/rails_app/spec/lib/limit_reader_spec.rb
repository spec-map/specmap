RSpec.describe LimitReader do
  it "reads the page size" do
    expect(described_class.page_size).to eq(25)
  end
end
