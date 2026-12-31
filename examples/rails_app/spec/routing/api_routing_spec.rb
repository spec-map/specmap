RSpec.describe "api routing", type: :routing do
  it "routes shelf export" do
    expect(get: "/api/shelves/1/export").to route_to("api/shelves#export", id: "1")
  end

  it "routes admin library updates" do
    expect(patch: "/admin/libraries/1").to route_to("admin/libraries#update", id: "1")
  end
end
