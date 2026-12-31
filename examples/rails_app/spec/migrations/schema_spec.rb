RSpec.describe "schema" do
  it "has the shelves table with a jsonb data column on rows" do
    expect(ActiveRecord::Base.connection.column_exists?(:shelf_items, :data, :jsonb)).to be(true)
  end
end
