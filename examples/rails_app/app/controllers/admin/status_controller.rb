module Admin
  class StatusController < ActionController::Base
    def show = render(plain: "ok")
  end
end
