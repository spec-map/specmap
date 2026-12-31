module Reports
  class DigestJob
    include Sidekiq::Job

    sidekiq_options queue: :reports

    def perform(library_id) = library_id
  end
end
