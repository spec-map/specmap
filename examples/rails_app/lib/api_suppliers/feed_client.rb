require "net/http"
require "json"

module ApiSuppliers
  # External HTTP supplier (stubbed with WebMock in specs).
  class FeedClient
    ENDPOINT = URI("https://llm.example.test/v1/score")

    def score(hold_text)
      response = Net::HTTP.post(ENDPOINT, { text: hold_text }.to_json, "Content-Type" => "application/json")
      JSON.parse(response.body).fetch("score")
    end
  end
end
