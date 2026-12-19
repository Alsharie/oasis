<script lang="ts">
  import { DOCTOR_BODY, DOCTOR_TITLE } from '../checkin';
</script>

<div class="doctor" role="alert">
  <b>{DOCTOR_TITLE}</b>
  <p>{DOCTOR_BODY}</p>
</div>

<style>
  .doctor {
    background: #7f1d1d;
    color: #fee2e2;
    border-radius: 12px;
    padding: 16px 18px;
  }
  b {
    font-size: 16px;
  }
  p {
    margin: 6px 0 0;
  }
</style>
