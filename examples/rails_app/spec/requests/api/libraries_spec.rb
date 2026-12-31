RSpec.describe "Api::Libraries" do
  let(:user) { create(:user) }

  it "requires authentication" do
    get "/api/libraries"
    expect(response).to have_http_status(:unauthorized)
  end

  it "lists the user's libraries" do
    Libraries::Create.new(owner: user, name: "Acme").call
    get "/api/libraries", headers: auth_headers(user)
    expect(response.parsed_body.map { |w| w["name"] }).to eq(["Acme"])
  end

  it "creates a library" do
    post "/api/libraries", params: { name: "New" }, headers: auth_headers(user)
    expect(response).to have_http_status(:created)
  end
end
