module Support
  module Helpers
    module Session
      def auth_headers(user) = { "X-User-Id" => user.id.to_s }
    end
  end
end
