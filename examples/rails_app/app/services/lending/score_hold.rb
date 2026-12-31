module Lending
  class ScoreHold
    def initialize(hold, client: ApiSuppliers::FeedClient.new)
      @hold = hold
      @client = client
    end

    def call
      @hold.update!(score: @client.score(@hold.text))
      @hold
    end
  end
end
