RSpec.describe "Api::Shelves" do
  let(:user) { create(:user) }
  let(:library) { create(:library) }
  let(:shelf) { create(:shelf, library: library) }

  before { create(:enrollment, user: user, library: library, role: :editor) }

  it "lists shelves with row counts" do
    create(:shelf_item, shelf: shelf)
    get "/api/shelves", headers: auth_headers(user)
    expect(response.parsed_body.first).to include("id" => shelf.id, "rows" => 1)
  end

  it "shows a shelf the user can view" do
    get "/api/shelves/#{shelf.id}", headers: auth_headers(user)
    expect(response).to have_http_status(:ok)
  end

  it "forbids showing a shelf from another library" do
    other = create(:shelf)
    get "/api/shelves/#{other.id}", headers: auth_headers(user)
    expect(response).to have_http_status(:forbidden)
  end

  it "exports CSV" do
    create(:shelf_item, shelf: shelf)
    get "/api/shelves/#{shelf.id}/export", headers: auth_headers(user)
    expect(response.body).to start_with("keyword,volume")
  end

  it "creates a shelf" do
    post "/api/shelves", params: { library_id: library.id, name: "G" }, headers: auth_headers(user)
    expect(response).to have_http_status(:created)
  end
end
