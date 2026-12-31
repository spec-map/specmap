require "tempfile"

RSpec.describe "opening a file object" do
  it "reads a file back through File.open" do
    Tempfile.create("pathlike") do |file|
      file.write("data")
      file.flush
      expect(File.open(file).read).to eq("data")
    end
  end
end
