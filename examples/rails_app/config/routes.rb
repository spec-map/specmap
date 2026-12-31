Rails.application.routes.draw do
  # Split route files, as in a production app (config/routes/*.rb).
  draw(:api)
  draw(:admin)
end
