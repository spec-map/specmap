Rails.application.configure do
  config.enable_reloading = false
  # Mirrors a production app: eager load only on CI.
  config.eager_load = ENV["CI"].present?
  config.consider_all_requests_local = true
  config.cache_store = :null_store
  config.action_controller.allow_forgery_protection = false
  config.action_mailer.delivery_method = :test
  config.action_mailer.default_url_options = { host: "example.test" }
  config.active_support.deprecation = :stderr
  config.active_job.queue_adapter = :test
end
