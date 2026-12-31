require_relative "reindex"

namespace :search do
  desc "Prints how many batches a reindex takes"
  task :reindex, [:total] do |_task, arguments|
    puts Search::Reindex.batches(arguments[:total].to_i, 500)
  end
end
