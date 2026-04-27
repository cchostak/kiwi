import http from 'k6/http';
import { check, sleep } from 'k6';

export const options = {
  stages: [
    { duration: '5s', target: 20 }, // Ramp up to 20 users
    { duration: '15s', target: 20 }, // Hold 20 users for 15s
    { duration: '5s', target: 0 }, // Ramp down to 0
  ],
  thresholds: {
    http_req_duration: ['p(95)<500'], // 95% of requests must complete below 500ms
  },
};

const BASE_URL = __ENV.API_URL || 'http://localhost:8000';

export default function () {
  // 1. Check health
  const healthRes = http.get(`${BASE_URL}/api/v1/health`);
  check(healthRes, {
    'health check is 200': (r) => r.status === 200,
  });

  // 2. Create User
  const payload = JSON.stringify({
    username: `k6user_${__VU}_${__ITER}`,
    email: `k6user_${__VU}_${__ITER}@example.com`,
  });

  const params = {
    headers: {
      'Content-Type': 'application/json',
    },
  };

  const createRes = http.post(`${BASE_URL}/api/v1/users`, payload, params);
  
  check(createRes, {
    'user created successfully': (r) => r.status === 201,
  });

  sleep(1);
}
