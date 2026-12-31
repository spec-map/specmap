require "spec_helper"
ENV["RAILS_ENV"] ||= "test"
require_relative "../config/environment"
abort("The Rails environment is running in production mode!") if Rails.env.production?
require "rspec/rails"
require "webmock/rspec"
require "sidekiq/testing"

# Global dependency: every support file is loaded by every spec.
Dir[Rails.root.join("spec/support/**/*.rb")].sort.each { |f| require f }

begin
  ActiveRecord::Migration.maintain_test_schema!
rescue ActiveRecord::PendingMigrationError => e
  puts e.to_s.strip
  exit 1
end

# Global dependency: loads every db/functions/*.sql.
require "sql_functions_loader"
SqlFunctionsLoader.load_all

RSpec.configure do |config|
  config.use_transactional_fixtures = true
  config.fixture_paths = [Rails.root.join("spec/fixtures")]
  config.infer_spec_type_from_file_location!
  config.filter_rails_from_backtrace!
  config.include FactoryBot::Syntax::Methods
  config.include Support::Helpers::Session, type: :request
  config.before { Sidekiq::Worker.clear_all }
  config.before(:suite) { Rails.application.load_tasks }
  config.after(:suite) { SuiteReport.finish }
end
