namespace :admin do
  resources :libraries, only: %i[index update]
  resource :status, only: :show, controller: :status
end
