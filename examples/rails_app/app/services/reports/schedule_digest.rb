module Reports
  module ScheduleDigest
    def self.call(library_id) = DigestJob.perform_async(library_id)
  end
end
