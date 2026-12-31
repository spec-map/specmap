FactoryBot.define do
  factory :enrollment do
    user
    library
    role { :viewer }
  end
end
