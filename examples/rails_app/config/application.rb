require_relative "boot"

require "rails"
require "active_model/railtie"
require "active_job/railtie"
require "active_record/railtie"
require "action_controller/railtie"
require "action_mailer/railtie"

Bundler.require(*Rails.groups)

module ExampleApp
  class Application < Rails::Application
    config.load_defaults 8.1

    # Mirrors a production app: lib/ is autoloaded AND eager-loaded.
    config.autoload_lib(ignore: %w[tasks])
    config.api_only = true
    config.active_job.queue_adapter = :sidekiq
    config.active_record.schema_format = :ruby
  end
end
