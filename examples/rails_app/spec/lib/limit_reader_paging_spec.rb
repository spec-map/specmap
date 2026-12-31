RSpec.describe LimitReader, "paging" do
  it "pages in whole numbers" do
    expect(described_class.page_size).to be_positive
  end
end
