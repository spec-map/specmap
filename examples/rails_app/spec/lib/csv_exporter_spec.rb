RSpec.describe CsvExporter do
  it "writes headers and rows" do
    out = described_class.new(headers: %w[a b], rows: [{ "a" => 1, "b" => 2 }]).call
    expect(out).to eq("a,b\n1,2\n")
  end
end
