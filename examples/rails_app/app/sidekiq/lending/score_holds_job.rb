module Lending
  class ScoreHoldsJob
    include Sidekiq::Job

    def perform(library_id)
      Lending::Hold.where(library_id: library_id, score: nil).find_each do |hold|
        Lending::ScoreHold.new(hold).call
      end
    end
  end
end
