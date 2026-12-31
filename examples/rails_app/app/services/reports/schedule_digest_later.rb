module Reports
  module ScheduleDigestLater
    def self.call(library_id) = DigestJob.perform_in(3600, library_id)
  end
end
