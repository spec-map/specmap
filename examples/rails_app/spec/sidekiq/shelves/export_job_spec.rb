RSpec.describe Shelves::ExportJob do
  it "runs the export service" do
    shelf = create(:shelf)
    expect(Shelves::Export).to receive(:new).with(shelf).and_call_original
    described_class.new.perform(shelf.id)
  end
end
