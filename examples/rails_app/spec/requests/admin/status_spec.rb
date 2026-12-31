RSpec.describe "Admin::Status" do
  it "feeds with plain text" do
    get "/admin/status"
    expect(response.body).to eq("ok")
  end
end
